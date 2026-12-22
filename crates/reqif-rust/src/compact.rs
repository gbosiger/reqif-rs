use std::ops::Range;

use quote::ToTokens;
use reqif_core::{
    authoring::{
        AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration, ReservedRustAttribute,
        rust_item_locator,
    },
    events::Value,
    source::LoadedSource,
    store::Diagnostic,
};
use syn::{
    Expr, ExprLit, Lit, Meta, Token, parse::Parse, parse::ParseStream, punctuated::Punctuated,
    spanned::Spanned, visit::Visit,
};
use toml_edit::{Document, Item};

use crate::doc_source::DocSource;

pub(crate) struct Collector<'a> {
    pub authoring: AuthoringResource,
    pub errors: Vec<Diagnostic>,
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

struct DocFence {
    lang: String,
    body: String,
    body_start: usize,
    opener: Range<usize>,
    source: DocSource,
}

impl DocFence {
    fn source_span(&self, span: Range<usize>) -> Option<Range<usize>> {
        if span.end > self.body.len() {
            return None;
        }
        if span.start == self.body.len() {
            // EOF belongs to the end of the body, even if the closing marker
            // is in a separate doc comment.
            let last = self.body_start + self.body.len().checked_sub(1)?;
            return self
                .source
                .span(last..last + 1)
                .map(|span| span.end..span.end);
        }
        self.source
            .span(self.body_start + span.start..self.body_start + span.end)
    }
}

fn toml_value(value: &toml_edit::Value, fence: &DocFence) -> AuthoringValue {
    let span = value
        .span()
        .and_then(|span| fence.source_span(span))
        .unwrap_or(fence.opener.start..fence.opener.start);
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

fn reserved_attribute(attribute: &syn::Attribute) -> Option<ReservedRustAttribute> {
    let ident = attribute.path().get_ident()?;
    ReservedRustAttribute::from_path(&ident.to_string())
}

fn doc_fence(
    attrs: &[syn::Attribute],
    source: &LoadedSource,
) -> Result<Option<DocFence>, Diagnostic> {
    let mut text = String::new();
    let mut source_map = DocSource::default();
    for attr in attrs
        .iter()
        .filter(|attr| reserved_attribute(attr) == Some(ReservedRustAttribute::Doc))
    {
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
        source_map.push_literal(text.len(), &value, lit, source.buffer());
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
        let opener = relevant.then(|| {
            let start = start + line.len() - fence.len();
            source_map
                .span(start..start + fence.len())
                .expect("every byte of the collected documentation has a source mapping")
        });
        let Some((close, _, _)) = lines_with_offsets.find(|(_, _, line)| {
            let fence = line.trim_matches([' ', '\t']);
            fence.len() >= count && fence.bytes().all(|byte| byte == marker)
        }) else {
            if let Some(opener) = opener {
                return Err(Diagnostic::at(
                    source.path(),
                    Some(opener),
                    "unterminated ReqIF documentation fence",
                ));
            }
            break;
        };
        if let Some(opener) = opener {
            if found.is_some() {
                return Err(Diagnostic::at(
                    source.path(),
                    Some(opener),
                    "item cannot contain more than one ReqIF documentation fence",
                ));
            }
            found = Some((lang, body_start, close, opener));
        }
    }
    Ok(found.map(|(lang, body_start, close, opener)| DocFence {
        lang: lang.to_string(),
        body: text[body_start..close].to_string(),
        body_start,
        opener,
        source: source_map,
    }))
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

    fn doc_declaration(
        &self,
        attributes: &[syn::Attribute],
    ) -> Result<Option<Declaration>, Diagnostic> {
        let Some(fence) = doc_fence(attributes, self.source)? else {
            return Ok(None);
        };
        let diagnostic = |span: Option<Range<usize>>, message: &str| {
            let span = span
                .and_then(|span| fence.source_span(span))
                .unwrap_or_else(|| fence.opener.clone());
            Diagnostic::at(self.source.path(), Some(span), message)
        };
        let document = Document::parse(fence.body.as_str()).map_err(|error| {
            diagnostic(
                error.span(),
                &format!("invalid ReqIF documentation TOML: {}", error.message()),
            )
        })?;
        let table = document.as_table();
        let mut entries = Vec::new();
        for (key, item) in table.iter() {
            let Item::Value(value) = item else {
                return Err(diagnostic(
                    item.span()
                        .or_else(|| table.key(key).and_then(|key| key.span())),
                    "ReqIF documentation fence cannot contain TOML tables",
                ));
            };
            entries.push((key.to_string(), toml_value(value, &fence)));
        }
        let id = table.get("id").and_then(Item::as_value);
        if !matches!(id, Some(toml_edit::Value::String(_))) {
            return Err(diagnostic(
                id.and_then(toml_edit::Value::span),
                "ReqIF documentation fence requires an id string",
            ));
        }
        let span = fence.opener.start..fence.opener.start;
        if !table.contains_key("alternative_id") {
            let locator = rust_item_locator(&self.context.join("::"));
            entries.push((
                "alternative_id".into(),
                AuthoringValue {
                    kind: AuthoringValueKind::Scalar(Value::String(locator.into())),
                    span: span.clone(),
                },
            ));
        }
        Ok(Some(Declaration {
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
                span,
            },
            modules: self.modules.clone(),
        }))
    }

    fn annotations(&mut self, attributes: &[syn::Attribute]) {
        match self.doc_declaration(attributes) {
            Ok(Some(declaration)) => self.authoring.declarations.push(declaration),
            Ok(None) => {}
            Err(error) => self.errors.push(error),
        }

        for attr in attributes {
            let structural_family = match reserved_attribute(attr) {
                Some(ReservedRustAttribute::Doc) => continue,
                Some(ReservedRustAttribute::Specification) => Some("specification"),
                Some(ReservedRustAttribute::Hierarchy) => Some("spec-hierarchy"),
                _ => None,
            };
            let span = attr.span().byte_range();
            let scalar = |value| AuthoringValue {
                kind: AuthoringValueKind::Scalar(value),
                span: span.clone(),
            };
            let deferred_error = |error: syn::Error| AuthoringValue {
                kind: AuthoringValueKind::Scalar(Value::String(error.to_string().into())),
                span: error.span().byte_range(),
            };
            if let Some(family) = structural_family {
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
                            family: family.into(),
                            value: AuthoringValue {
                                kind: AuthoringValueKind::Table(fields),
                                span,
                            },
                            modules: self.modules.clone(),
                        });
                    }
                    Err(error) => self.errors.push(Diagnostic::at(
                        self.source.path(),
                        Some(error.span().byte_range()),
                        error.to_string(),
                    )),
                }
                continue;
            }
            let attribute_path = attr.path();
            let mut path = attribute_path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");
            if attribute_path.leading_colon.is_some() {
                path.insert_str(0, "::");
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
                Err(error) => entries.push(("error".into(), deferred_error(error))),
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
                Err(error) => entries.push(("error".into(), deferred_error(error))),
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
