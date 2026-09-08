use std::collections::HashMap;

use quote::ToTokens;
use reqif_core::{
    authoring::{
        Annotation, AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration,
        source_locator,
    },
    events::Value,
    source::LoadedSource,
};
use reqif_syntax::{AttributeFields, Fields, Target, TraceArgs, ValueKind};
use syn::{spanned::Spanned, visit::Visit};

pub(crate) struct Collector<'a> {
    pub authoring: AuthoringResource,
    pub errors: Vec<syn::Error>,
    wrappers: &'a HashMap<String, syn::Ident>,
    source: &'a LoadedSource,
    context: Vec<String>,
    modules: Vec<String>,
}

fn recognized(path: &syn::Path, name: &str) -> bool {
    path.is_ident(name) || super::qualified(path, "reqif_macros", name)
}

fn fields(fields: Vec<reqif_syntax::Field>) -> AuthoringValueKind {
    AuthoringValueKind::Table(
        fields
            .into_iter()
            .map(|field| (field.key, value(field.value)))
            .collect(),
    )
}

fn value(value: reqif_syntax::Value) -> AuthoringValue {
    AuthoringValue {
        span: value.span.byte_range(),
        kind: match value.kind {
            ValueKind::String(s) => AuthoringValueKind::Scalar(Value::String(s.value().into())),
            ValueKind::Boolean(b) => AuthoringValueKind::Scalar(Value::Boolean(b)),
            ValueKind::Integer(n) => AuthoringValueKind::Scalar(Value::Integer(n)),
            ValueKind::Float(n) => AuthoringValueKind::Scalar(Value::Float(n)),
            ValueKind::Table(entries) => fields(entries),
            ValueKind::Array(entries) => {
                AuthoringValueKind::Array(entries.into_iter().map(self::value).collect())
            }
        },
    }
}

impl<'a> Collector<'a> {
    pub fn new(wrappers: &'a HashMap<String, syn::Ident>, source: &'a LoadedSource) -> Self {
        Self {
            authoring: AuthoringResource::default(),
            errors: Vec::new(),
            wrappers,
            source,
            context: Vec::new(),
            modules: Vec::new(),
        }
    }

    fn declaration(&mut self, invocation: &syn::Macro, symbol: Option<String>) {
        let parsed = invocation.parse_body::<Fields>().and_then(|fields| {
            fields.id()?;
            Ok(fields)
        });
        match parsed {
            Ok(parsed) => self.authoring.declarations.push(Declaration {
                family: "spec-object".into(),
                symbol,
                value: AuthoringValue {
                    kind: fields(parsed.0),
                    span: invocation.span().byte_range(),
                },
            }),
            Err(error) => {
                let span = if error.span().source_text().is_none() {
                    invocation.delimiter.span().close()
                } else {
                    error.span()
                };
                self.errors.push(syn::Error::new(span, error.to_string()));
            }
        }
    }

    fn annotations(&mut self, attributes: &[syn::Attribute]) {
        for attr in attributes {
            let span = attr.span().byte_range();
            if let Some((_, family)) = [
                ("reqif_spec", "spec-object"),
                ("reqif_relation", "spec-relation"),
            ]
            .into_iter()
            .find(|(name, _)| recognized(attr.path(), name))
            {
                let parsed = attr.parse_args::<AttributeFields>().and_then(|parsed| {
                    parsed.id()?;
                    Ok(parsed)
                });
                match parsed {
                    Ok(parsed) => {
                        let AuthoringValueKind::Table(mut entries) = fields(parsed.0) else {
                            unreachable!()
                        };
                        if !entries.iter().any(|(key, _)| key == "alternative_id") {
                            match source_locator(self.source, span.clone()) {
                                Ok(locator) => entries.push((
                                    "alternative_id".into(),
                                    AuthoringValue {
                                        kind: AuthoringValueKind::Scalar(Value::String(
                                            locator.into(),
                                        )),
                                        span: span.clone(),
                                    },
                                )),
                                Err(error) => {
                                    self.errors
                                        .push(syn::Error::new(attr.span(), error.message));
                                    continue;
                                }
                            }
                        }
                        self.authoring.declarations.push(Declaration {
                            family: family.into(),
                            symbol: None,
                            value: AuthoringValue {
                                kind: AuthoringValueKind::Table(entries),
                                span,
                            },
                        });
                    }
                    Err(error) => {
                        let span = if error.span().source_text().is_none() {
                            attr.span()
                        } else {
                            error.span()
                        };
                        self.errors.push(syn::Error::new(span, error.to_string()));
                    }
                }
                continue;
            }
            let legacy = ["implements", "tests"]
                .into_iter()
                .find(|name| super::qualified(attr.path(), "reqif_macros", name));
            let explicit = recognized(attr.path(), "trace");
            let mut profile = None;
            let parsed = if explicit {
                attr.parse_args::<TraceArgs>().map(|args| {
                    profile = Some(args.profile);
                    args.target
                })
            } else {
                attr.parse_args::<Target>()
            };
            let scalar = |value| AuthoringValue {
                kind: AuthoringValueKind::Scalar(value),
                span: span.clone(),
            };
            let mut entries = vec![
                (
                    "path".into(),
                    scalar(Value::String(
                        attr.path()
                            .segments
                            .iter()
                            .map(|s| s.ident.to_string())
                            .collect::<Vec<_>>()
                            .join("::")
                            .into(),
                    )),
                ),
                (
                    "item".into(),
                    scalar(Value::String(self.context.join("::").into())),
                ),
            ];
            if let Some(profile) = profile {
                entries.push((
                    "profile".into(),
                    AuthoringValue {
                        kind: AuthoringValueKind::Scalar(Value::String(profile.value().into())),
                        span: profile.span().byte_range(),
                    },
                ));
            }
            match parsed {
                Ok(target) => {
                    let target_span = match &target {
                        Target::Identifier(id) => id.span(),
                        Target::Symbol(path) => path.span(),
                    }
                    .byte_range();
                    let (target, symbolic) = match target {
                        Target::Identifier(id) => (id.value(), false),
                        Target::Symbol(path) => {
                            let name = path
                                .segments
                                .iter()
                                .map(|s| s.ident.to_string())
                                .collect::<Vec<_>>()
                                .join("::");
                            // Bare symbols are module-relative. Multi-segment paths
                            // are exact authoring names, not Rust import resolution.
                            let name = if path.segments.len() == 1
                                && path.leading_colon.is_none()
                                && !self.modules.is_empty()
                            {
                                format!("{}::{name}", self.modules.join("::"))
                            } else {
                                name
                            };
                            (name, true)
                        }
                    };
                    if let Some(profile) = legacy {
                        self.authoring.annotations.push(Annotation {
                            profile: profile.into(),
                            target,
                            symbolic,
                            item: self.context.join("::"),
                            span: attr.span().byte_range(),
                        });
                        continue;
                    }
                    entries.push((
                        "target".into(),
                        AuthoringValue {
                            kind: AuthoringValueKind::Scalar(Value::String(target.into())),
                            span: target_span,
                        },
                    ));
                    entries.push(("symbolic".into(), scalar(Value::Boolean(symbolic))));
                }
                Err(error) if explicit || legacy.is_some() => {
                    self.errors.push(error);
                    continue;
                }
                Err(_) => entries.push((
                    "error".into(),
                    scalar(Value::String(
                        "annotation expects one string ID or symbol path".into(),
                    )),
                )),
            }
            self.authoring.declarations.push(Declaration {
                family: "annotation-use".into(),
                symbol: None,
                value: AuthoringValue {
                    kind: AuthoringValueKind::Table(entries),
                    span,
                },
            });
        }
    }
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        // Item attributes only: fields, variants, parameters and expressions are
        // deliberately not annotation sites. Opaque macro bodies stay opaque.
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
        if let Some(name) = &name {
            self.context.push(name.clone());
        }
        self.annotations(attrs);
        syn::visit::visit_item(self, item);
        if name.is_some() {
            self.context.pop();
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.modules.push(item.ident.to_string());
        syn::visit::visit_item_mod(self, item);
        self.modules.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.context.push(item.sig.ident.to_string());
        self.annotations(&item.attrs);
        syn::visit::visit_impl_item_fn(self, item);
        self.context.pop();
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        if let syn::Expr::Macro(expr) = &*item.expr
            && recognized(&expr.mac.path, "reqif")
        {
            let mut symbol = self.modules.clone();
            symbol.push(item.ident.to_string());
            self.declaration(&expr.mac, Some(symbol.join("::")));
            return;
        }
        syn::visit::visit_item_const(self, item);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") && item.ident.is_some() {
            return;
        }
        syn::visit::visit_item_macro(self, item);
    }

    fn visit_macro(&mut self, invocation: &'ast syn::Macro) {
        if recognized(&invocation.path, "reqif") {
            self.declaration(invocation, None);
            return;
        }
        let field = invocation
            .path
            .get_ident()
            .and_then(|name| self.wrappers.get(&name.to_string()));
        if let Some(field) = field {
            // Legacy collection reports envelope errors; this pass only visits
            // successfully parsed items, never opaque macro templates.
            let parsed = invocation.parse_body_with(|input: syn::parse::ParseStream| {
                let actual: syn::Ident = input.parse()?;
                if actual != *field {
                    return Err(syn::Error::new(actual.span(), "wrong wrapper field"));
                }
                input.parse::<syn::Token![=]>()?;
                input.parse::<syn::LitStr>()?;
                input.parse::<syn::Token![;]>()?;
                let mut items = Vec::new();
                while !input.is_empty() {
                    items.push(input.parse::<syn::Item>()?);
                }
                Ok(items)
            });
            if let Ok(items) = parsed {
                for item in &items {
                    self.visit_item(item);
                }
            }
        }
    }
}
