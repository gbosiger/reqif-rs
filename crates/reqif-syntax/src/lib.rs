//! Model-independent token syntax shared by the Rust collector and proc macros.
use proc_macro2::Span;
use syn::{
    Token,
    ext::IdentExt,
    parse::{Parse, ParseStream},
};

pub struct Field {
    pub key: String,
    pub value: Value,
}

pub struct Value {
    pub kind: ValueKind,
    pub span: Span,
}

pub enum ValueKind {
    String(syn::LitStr),
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Table(Vec<Field>),
    Array(Vec<Value>),
}

pub struct Fields(pub Vec<Field>);

/// Generic attribute fields: `key = VALUE` or `key(nested = VALUE)`.
/// Braced maps retain the legacy `key: VALUE` syntax through [`Value`].
/// Parsing preserves order and duplicate keys; model validation is deferred.
pub struct AttributeFields(pub Vec<Field>);

impl Parse for AttributeFields {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut fields = Vec::new();
        while !input.is_empty() {
            let key = input.call(syn::Ident::parse_any)?.unraw().to_string();
            let value = if input.peek(syn::token::Paren) {
                let content;
                let parens = syn::parenthesized!(content in input);
                Value {
                    kind: ValueKind::Table(content.parse::<AttributeFields>()?.0),
                    span: parens.span.join(),
                }
            } else {
                input.parse::<Token![=]>()?;
                input.parse()?
            };
            fields.push(Field { key, value });
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Self(fields))
    }
}

impl AttributeFields {
    /// Requires exactly one `id`, containing an unsuffixed string literal.
    /// Other fields and ReqIF constraints are not validated here.
    pub fn id(&self) -> syn::Result<&syn::LitStr> {
        let mut ids = self.0.iter().filter(|field| field.key == "id");
        let field = ids.next().ok_or_else(|| {
            syn::Error::new(Span::call_site(), "attribute requires an id string literal")
        })?;
        if let Some(duplicate) = ids.next() {
            return Err(syn::Error::new(duplicate.value.span, "duplicate id"));
        }
        match &field.value.kind {
            ValueKind::String(id) => Ok(id),
            _ => Err(syn::Error::new(
                field.value.span,
                "id must be a string literal",
            )),
        }
    }
}

/// Syntax-only trace arguments. Both fields are required, in either order.
/// `profile` is an unsuffixed string; `target` is a string or plain symbolic path.
pub struct TraceArgs {
    pub profile: syn::LitStr,
    pub target: TargetList,
}

impl Parse for TraceArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut profile = None;
        let mut target = None;
        while !input.is_empty() {
            let key = input.call(syn::Ident::parse_any)?;
            input.parse::<Token![=]>()?;
            match key.unraw().to_string().as_str() {
                "profile" if profile.is_none() => {
                    let literal: syn::LitStr = input.parse()?;
                    if !literal.suffix().is_empty() {
                        return Err(syn::Error::new(
                            literal.span(),
                            "profile cannot have a suffix",
                        ));
                    }
                    profile = Some(literal);
                }
                "target" if target.is_none() => target = Some(input.parse()?),
                "profile" | "target" => {
                    return Err(syn::Error::new(key.span(), "duplicate trace field"));
                }
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        "unknown trace field; expected profile or target",
                    ));
                }
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Self {
            profile: profile
                .ok_or_else(|| syn::Error::new(input.span(), "trace requires profile"))?,
            target: target.ok_or_else(|| syn::Error::new(input.span(), "trace requires target"))?,
        })
    }
}

impl Parse for Fields {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut fields = Vec::new();
        while !input.is_empty() {
            let key = if input.peek(syn::LitStr) {
                let key: syn::LitStr = input.parse()?;
                if !key.suffix().is_empty() {
                    return Err(syn::Error::new(key.span(), "keys cannot have suffixes"));
                }
                key.value()
            } else {
                input.call(syn::Ident::parse_any)?.unraw().to_string()
            };
            input.parse::<Token![:]>()?;
            fields.push(Field {
                key,
                value: input.parse()?,
            });
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Self(fields))
    }
}

impl Fields {
    /// Compilation needs only the literal identifier; core validates the schema.
    pub fn id(&self) -> syn::Result<&syn::LitStr> {
        let field = self
            .0
            .iter()
            .find(|field| field.key == "id")
            .ok_or_else(|| {
                syn::Error::new(Span::call_site(), "reqif! requires an id string literal")
            })?;
        match &field.value.kind {
            ValueKind::String(id) => Ok(id),
            _ => Err(syn::Error::new(
                field.value.span,
                "id must be a string literal",
            )),
        }
    }
}

impl Parse for Value {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(syn::token::Brace) {
            let content;
            let braces = syn::braced!(content in input);
            return Ok(Self {
                kind: ValueKind::Table(content.parse::<Fields>()?.0),
                span: braces.span.join(),
            });
        }
        if input.peek(syn::token::Bracket) {
            let content;
            let brackets = syn::bracketed!(content in input);
            let values = content.parse_terminated(Value::parse, Token![,])?;
            return Ok(Self {
                kind: ValueKind::Array(values.into_iter().collect()),
                span: brackets.span.join(),
            });
        }
        let negative = input.parse::<Option<Token![-]>>()?;
        let literal: syn::Lit = input.parse()?;
        let span = negative
            .as_ref()
            .and_then(|minus| minus.span.join(literal.span()))
            .unwrap_or(literal.span());
        let sign = if negative.is_some() { "-" } else { "" };
        let kind = match literal {
            syn::Lit::Str(s) if negative.is_none() && s.suffix().is_empty() => ValueKind::String(s),
            syn::Lit::Bool(b) if negative.is_none() => ValueKind::Boolean(b.value),
            syn::Lit::Int(n) if n.suffix().is_empty() => {
                let value = format!("{sign}{}", n.base10_digits())
                    .parse::<i64>()
                    .map_err(|_| syn::Error::new(span, "integer must fit in i64"))?;
                ValueKind::Integer(value)
            }
            syn::Lit::Float(n) if n.suffix().is_empty() => {
                let value = format!("{sign}{}", n.base10_digits())
                    .parse::<f64>()
                    .map_err(|_| syn::Error::new(span, "invalid float"))?;
                if !value.is_finite() {
                    return Err(syn::Error::new(span, "float must be finite"));
                }
                ValueKind::Float(value)
            }
            _ => {
                return Err(syn::Error::new(
                    span,
                    "expected an unsuffixed string, boolean, integer, or float literal",
                ));
            }
        };
        Ok(Self { kind, span })
    }
}

pub enum Target {
    Symbol(syn::Path),
    Identifier(syn::LitStr),
}

/// One or more literal/symbolic targets used by annotation profiles.
pub struct TargetList(pub Vec<Target>);

impl Parse for TargetList {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(syn::token::Bracket) {
            let content;
            syn::bracketed!(content in input);
            let values = content.parse_terminated(Target::parse, Token![,])?;
            if values.is_empty() {
                return Err(syn::Error::new(
                    content.span(),
                    "target list cannot be empty",
                ));
            }
            Ok(Self(values.into_iter().collect()))
        } else {
            Ok(Self(vec![input.parse()?]))
        }
    }
}

impl TargetList {
    /// Parses one or more comma-separated targets at an attribute's top level.
    pub fn parse_attribute(input: ParseStream) -> syn::Result<Self> {
        let values = input.parse_terminated(Target::parse, Token![,])?;
        if values.is_empty() {
            return Err(syn::Error::new(input.span(), "target list cannot be empty"));
        }
        Ok(Self(values.into_iter().collect()))
    }
}

impl Parse for Target {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(syn::LitStr) {
            let value: syn::LitStr = input.parse()?;
            if !value.suffix().is_empty() {
                return Err(syn::Error::new(value.span(), "target cannot have a suffix"));
            }
            Ok(Self::Identifier(value))
        } else {
            let path: syn::Path = input.parse()?;
            if path
                .segments
                .iter()
                .any(|segment| !segment.arguments.is_none())
            {
                return Err(syn::Error::new_spanned(
                    path,
                    "target must be a plain symbolic path",
                ));
            }
            Ok(Self::Symbol(path))
        }
    }
}
