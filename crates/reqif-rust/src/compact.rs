use quote::ToTokens;
use reqif_core::{
    authoring::{
        AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration, rust_item_locator,
    },
    events::Value,
    source::LoadedSource,
};
use syn::{
    Expr, ExprLit, Lit, Meta, Token, parse::Parse, parse::ParseStream, punctuated::Punctuated,
    spanned::Spanned, visit::Visit,
};
use toml_edit::{ImDocument, Item};

pub(crate) struct Collector<'a> {
    pub authoring: AuthoringResource,
    pub errors: Vec<syn::Error>,
    source: &'a LoadedSource,
    context: Vec<String>,
    modules: Vec<String>,
}

struct Targets(Vec<syn::LitStr>);

struct NamedFields(Vec<(String, AuthoringValue)>);

impl Parse for Targets {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let values = input.parse_terminated(|input| input.parse::<syn::LitStr>(), Token![,])?;
        if values.is_empty() {
            return Err(syn::Error::new(
                input.span(),
                "annotation target list cannot be empty",
            ));
        }
        for value in &values {
            if !value.suffix().is_empty() {
                return Err(syn::Error::new(
                    value.span(),
                    "annotation target cannot have a suffix",
                ));
            }
        }
        Ok(Self(values.into_iter().collect()))
    }
}

fn expression_value(expression: &Expr) -> syn::Result<AuthoringValue> {
    let span = expression.span().byte_range();
    let kind = match expression {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) if value.suffix().is_empty() => {
            AuthoringValueKind::Scalar(Value::String(value.value().into()))
        }
        Expr::Lit(ExprLit {
            lit: Lit::Int(value),
            ..
        }) if value.suffix().is_empty() => {
            AuthoringValueKind::Scalar(Value::Integer(value.base10_parse()?))
        }
        Expr::Lit(ExprLit {
            lit: Lit::Float(value),
            ..
        }) if value.suffix().is_empty() => {
            AuthoringValueKind::Scalar(Value::Float(value.base10_parse()?))
        }
        Expr::Lit(ExprLit {
            lit: Lit::Bool(value),
            ..
        }) => AuthoringValueKind::Scalar(Value::Boolean(value.value)),
        Expr::Array(values) => AuthoringValueKind::Array(
            values
                .elems
                .iter()
                .map(expression_value)
                .collect::<syn::Result<_>>()?,
        ),
        _ => {
            return Err(syn::Error::new(
                expression.span(),
                "declaration values must be unsuffixed strings, numbers, booleans, or arrays",
            ));
        }
    };
    Ok(AuthoringValue { kind, span })
}

impl Parse for NamedFields {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let fields = Punctuated::<Meta, Token![,]>::parse_terminated(input)?;
        if fields.is_empty() {
            return Err(syn::Error::new(
                input.span(),
                "declaration field list cannot be empty",
            ));
        }
        fields
            .into_iter()
            .map(|field| {
                let Meta::NameValue(field) = field else {
                    return Err(syn::Error::new(
                        field.span(),
                        "declaration fields must use name = value",
                    ));
                };
                let Some(name) = field.path.get_ident() else {
                    return Err(syn::Error::new(
                        field.path.span(),
                        "declaration field names must be identifiers",
                    ));
                };
                Ok((name.to_string(), expression_value(&field.value)?))
            })
            .collect::<syn::Result<_>>()
            .map(Self)
    }
}

#[derive(Clone)]
struct DocLine {
    text: std::ops::Range<usize>,
    source_start: usize,
}

struct DocFence {
    lang: String,
    body: String,
    body_start: usize,
    source_start: usize,
    lines: Vec<DocLine>,
}

impl DocFence {
    fn source_span(&self, span: std::ops::Range<usize>) -> std::ops::Range<usize> {
        let map = |position: usize| {
            let position = self.body_start + position;
            self.lines
                .iter()
                .find(|line| line.text.start <= position && position <= line.text.end)
                .map(|line| line.source_start + position - line.text.start)
                .unwrap_or(self.source_start)
        };
        map(span.start)..map(span.end)
    }
}

fn toml_value(value: &toml_edit::Value, fence: &DocFence) -> AuthoringValue {
    let span = value
        .span()
        .map(|span| fence.source_span(span))
        .unwrap_or(fence.source_start..fence.source_start);
    let kind = match value {
        toml_edit::Value::String(v) => {
            AuthoringValueKind::Scalar(Value::String(v.value().clone().into()))
        }
        toml_edit::Value::Integer(v) => AuthoringValueKind::Scalar(Value::Integer(*v.value())),
        toml_edit::Value::Float(v) => AuthoringValueKind::Scalar(Value::Float(*v.value())),
        toml_edit::Value::Boolean(v) => AuthoringValueKind::Scalar(Value::Boolean(*v.value())),
        toml_edit::Value::Datetime(v) => {
            AuthoringValueKind::Scalar(Value::DateTime(v.value().to_string().into()))
        }
        toml_edit::Value::Array(v) => {
            AuthoringValueKind::Array(v.iter().map(|v| toml_value(v, fence)).collect())
        }
        toml_edit::Value::InlineTable(v) => AuthoringValueKind::Table(
            v.iter()
                .map(|(k, v)| (k.to_string(), toml_value(v, fence)))
                .collect(),
        ),
    };
    AuthoringValue { kind, span }
}

fn doc_fence(
    attrs: &[syn::Attribute],
    source: &LoadedSource,
) -> Result<Option<DocFence>, syn::Error> {
    let mut text = String::new();
    let mut starts = Vec::new();
    let mut lines = Vec::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("doc")) {
        let syn::Meta::NameValue(meta) = &attr.meta else {
            continue;
        };
        let syn::Expr::Lit(expr) = &meta.value else {
            continue;
        };
        let syn::Lit::Str(lit) = &expr.lit else {
            continue;
        };
        let value = lit.value();
        let source_span = attr.span().byte_range();
        let source_start = source_span.start
            + source.buffer()[source_span.clone()]
                .find(value.as_str())
                .unwrap_or(0);
        starts.push((text.len(), source_span.start));
        lines.push(DocLine {
            text: text.len()..text.len() + value.len(),
            source_start,
        });
        text.push_str(&value);
        text.push('\n');
    }
    let mut found = None;
    let mut lines_with_offsets = text.split_inclusive('\n').scan(0, |offset, raw| {
        let start = *offset;
        *offset += raw.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        Some((start, *offset, line))
    });
    while let Some((start, body_start, line)) = lines_with_offsets.next() {
        let fence = line.trim_start_matches([' ', '\t']);
        let Some(marker @ (b'`' | b'~')) = fence.as_bytes().first().copied() else {
            continue;
        };
        let count = fence.bytes().take_while(|&byte| byte == marker).count();
        let lang = &fence[count..];
        if count < 3 || (marker == b'`' && lang.contains('`')) {
            continue;
        }
        let relevant = marker == b'`'
            && count == 3
            && matches!(
                lang,
                "reqif-spec" | "reqif-relation" | "reqif-specification" | "reqif-hierarchy"
            );
        let Some((close, _, _)) = lines_with_offsets.find(|(_, _, line)| {
            let fence = line.trim_matches([' ', '\t']);
            fence.len() >= count && fence.bytes().all(|byte| byte == marker)
        }) else {
            if relevant {
                return Err(syn::Error::new(
                    attrs[0].span(),
                    "unterminated ReqIF documentation fence",
                ));
            }
            break;
        };
        if relevant {
            if found.is_some() {
                return Err(syn::Error::new(
                    attrs[0].span(),
                    "item cannot contain more than one ReqIF documentation fence",
                ));
            }
            let open = start + line.len() - fence.len();
            let attr_start = starts
                .iter()
                .rev()
                .find(|(at, _)| *at <= open)
                .map(|(_, at)| *at)
                .unwrap_or(attrs[0].span().byte_range().start);
            let attr_end = attrs
                .iter()
                .find(|attr| attr.span().byte_range().start == attr_start)
                .map(|attr| attr.span().byte_range().end)
                .unwrap_or(attr_start);
            let source_start = lines
                .iter()
                .find(|line| line.text.contains(&open))
                .map(|line| line.source_start + open - line.text.start)
                .filter(|&offset| {
                    source
                        .buffer()
                        .get(offset..attr_end)
                        .is_some_and(|text| text.starts_with(fence))
                })
                .unwrap_or_else(|| {
                    source.buffer()[attr_start..attr_end]
                        .find(fence)
                        .map_or(attr_start, |at| attr_start + at)
                });
            found = Some(DocFence {
                lang: lang.to_string(),
                body: text[body_start..close].to_string(),
                body_start,
                source_start,
                lines: lines.clone(),
            });
        }
    }
    Ok(found)
}

impl<'a> Collector<'a> {
    pub fn new(source: &'a LoadedSource) -> Self {
        Self {
            authoring: AuthoringResource::default(),
            errors: Vec::new(),
            source,
            context: Vec::new(),
            modules: Vec::new(),
        }
    }

    fn annotations(&mut self, attributes: &[syn::Attribute]) {
        match doc_fence(attributes, self.source) {
            Ok(Some(fence)) => match ImDocument::parse(fence.body.clone()) {
                Ok(document) => {
                    if !document.as_table().is_empty()
                        && document
                            .as_table()
                            .iter()
                            .any(|(_, item)| !matches!(item, Item::Value(_)))
                    {
                        self.errors.push(syn::Error::new(
                            attributes[0].span(),
                            "ReqIF documentation fence cannot contain TOML tables",
                        ));
                    } else {
                        let mut entries: Vec<_> = document
                            .as_table()
                            .iter()
                            .filter_map(|(key, item)| match item {
                                Item::Value(value) => {
                                    Some((key.to_string(), toml_value(value, &fence)))
                                }
                                _ => None,
                            })
                            .collect();
                        let ids: Vec<_> = entries.iter().filter(|(key, _)| key == "id").collect();
                        if ids.len() != 1
                            || !matches!(
                                ids.first().map(|(_, value)| &value.kind),
                                Some(AuthoringValueKind::Scalar(Value::String(_)))
                            )
                        {
                            self.errors.push(syn::Error::new(
                                attributes[0].span(),
                                "ReqIF documentation fence requires an id string",
                            ));
                        } else {
                            if !entries.iter().any(|(key, _)| key == "alternative_id") {
                                let locator = rust_item_locator(&self.context.join("::"));
                                entries.push((
                                    "alternative_id".into(),
                                    AuthoringValue {
                                        kind: AuthoringValueKind::Scalar(Value::String(
                                            locator.into(),
                                        )),
                                        span: fence.source_start..fence.source_start,
                                    },
                                ));
                            }
                            self.authoring.declarations.push(Declaration {
                                family: match fence.lang.as_str() {
                                    "reqif-spec" => "spec-object",
                                    "reqif-relation" => "spec-relation",
                                    "reqif-specification" => "specification",
                                    "reqif-hierarchy" => "spec-hierarchy",
                                    _ => unreachable!(),
                                }
                                .into(),
                                value: AuthoringValue {
                                    kind: AuthoringValueKind::Table(entries),
                                    span: fence.source_start..fence.source_start,
                                },
                                modules: self.modules.clone(),
                            });
                        }
                    }
                }
                Err(error) => self.errors.push(syn::Error::new(
                    attributes[0].span(),
                    format!("invalid ReqIF documentation TOML: {error}"),
                )),
            },
            Ok(None) => {}
            Err(error) => self.errors.push(error),
        }

        for attr in attributes {
            if attr.path().is_ident("doc") {
                continue;
            }
            let span = attr.span().byte_range();
            let scalar = |value| AuthoringValue {
                kind: AuthoringValueKind::Scalar(value),
                span: span.clone(),
            };
            let path = attr
                .path()
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");
            if matches!(path.as_str(), "reqif_hierarchy" | "reqif_specification") {
                match attr.parse_args::<NamedFields>() {
                    Ok(NamedFields(mut fields)) => {
                        if !fields.iter().any(|(key, _)| key == "alternative_id") {
                            fields.push((
                                "alternative_id".into(),
                                scalar(Value::String(
                                    rust_item_locator(&self.context.join("::")).into(),
                                )),
                            ));
                        }
                        self.authoring.declarations.push(Declaration {
                            family: if path == "reqif_hierarchy" {
                                "spec-hierarchy"
                            } else {
                                "specification"
                            }
                            .into(),
                            value: AuthoringValue {
                                kind: AuthoringValueKind::Table(fields),
                                span,
                            },
                            modules: self.modules.clone(),
                        });
                    }
                    Err(error) => self.errors.push(error),
                }
                continue;
            }
            let mut entries = vec![
                ("path".into(), scalar(Value::String(path.clone().into()))),
                (
                    "item".into(),
                    scalar(Value::String(self.context.join("::").into())),
                ),
            ];
            match attr.parse_args::<Targets>() {
                Ok(Targets(targets)) => {
                    let mut values: Vec<_> = targets
                        .into_iter()
                        .map(|target| AuthoringValue {
                            span: target.span().byte_range(),
                            kind: AuthoringValueKind::Scalar(Value::String(target.value().into())),
                        })
                        .collect();
                    entries.push((
                        "target".into(),
                        if values.len() == 1 {
                            values.pop().unwrap()
                        } else {
                            AuthoringValue {
                                kind: AuthoringValueKind::Array(values),
                                span: span.clone(),
                            }
                        },
                    ));
                }
                Err(error) => entries.push((
                    "error".into(),
                    scalar(Value::String(error.to_string().into())),
                )),
            }
            self.authoring.declarations.push(Declaration {
                family: "annotation-use".into(),
                value: AuthoringValue {
                    kind: AuthoringValueKind::Table(entries),
                    span: span.clone(),
                },
                modules: self.modules.clone(),
            });

            let mut entries = vec![
                ("path".into(), scalar(Value::String(path.into()))),
                (
                    "item".into(),
                    scalar(Value::String(self.context.join("::").into())),
                ),
            ];
            match attr.parse_args::<NamedFields>() {
                Ok(NamedFields(fields)) => entries.push((
                    "fields".into(),
                    AuthoringValue {
                        kind: AuthoringValueKind::Table(fields),
                        span: span.clone(),
                    },
                )),
                Err(error) => entries.push((
                    "error".into(),
                    scalar(Value::String(error.to_string().into())),
                )),
            }
            self.authoring.declarations.push(Declaration {
                family: "declaration-use".into(),
                value: AuthoringValue {
                    kind: AuthoringValueKind::Table(entries),
                    span,
                },
                modules: self.modules.clone(),
            });
        }
    }
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let (attrs, name) = match item {
            syn::Item::Const(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Enum(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::ExternCrate(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Fn(i) => (&i.attrs, Some(i.sig.ident.to_string())),
            syn::Item::ForeignMod(i) => (&i.attrs, None),
            syn::Item::Impl(i) => (
                &i.attrs,
                Some(i.self_ty.to_token_stream().to_string().replace(' ', "")),
            ),
            syn::Item::Macro(i) => (&i.attrs, i.ident.as_ref().map(ToString::to_string)),
            syn::Item::Mod(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Static(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Struct(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Trait(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::TraitAlias(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Type(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Union(i) => (&i.attrs, Some(i.ident.to_string())),
            syn::Item::Use(i) => (&i.attrs, None),
            _ => {
                syn::visit::visit_item(self, item);
                return;
            }
        };
        let is_module = matches!(item, syn::Item::Mod(module) if module.content.is_some());
        if let Some(name) = &name {
            self.context.push(name.clone());
            if is_module {
                self.modules.push(name.clone());
                self.authoring
                    .modules
                    .push(reqif_core::authoring::SourceModule {
                        path: self.modules.clone(),
                        span: item.span().byte_range(),
                    });
            }
        }
        self.annotations(attrs);
        syn::visit::visit_item(self, item);
        if name.is_some() {
            if is_module {
                self.modules.pop();
            }
            self.context.pop();
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.context.push(item.sig.ident.to_string());
        self.annotations(&item.attrs);
        syn::visit::visit_impl_item_fn(self, item);
        self.context.pop();
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") && item.ident.is_some() {
            return;
        }
        syn::visit::visit_item_macro(self, item);
    }
}
