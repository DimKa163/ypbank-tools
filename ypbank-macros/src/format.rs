use proc_macro::TokenStream;
use proc_macro2::Ident;
use syn::{Attribute, Data, Fields, Type};

pub struct FieldOrder{
    pub name: Ident,
    pub ty: Type,
    pub order: i64
}

pub fn fields<'a>(data: &'a Data, name: &'a Ident) -> Result<&'a Fields, TokenStream> {
    match &data {
        syn::Data::Struct(data) => Ok(&data.fields),
        _ => {
            Err(syn::Error::new_spanned(
                &name,
                "Only structs are supported",
            )
                .to_compile_error()
                .into())
        }
    }
}

pub fn get_ordered_fields(fields: &Fields) -> Result<Vec<FieldOrder>, TokenStream> {
    let mut ordered_field: Vec<FieldOrder> = Vec::with_capacity(fields.len());
    for field in fields {
        let field_name = field.ident.clone().unwrap();
        let attrs = &field.attrs;
        match attr_i64(attrs.as_slice(), "pos", "order") {
            Ok(order) => {
                ordered_field.push(FieldOrder{ name: field_name, ty: field.ty.clone(), order })
            }
            Err(s) => {
                return Err(s)
            }
        }
    }
    ordered_field.sort_by(|a, b| a.order.cmp(&b.order));
    Ok(ordered_field)
}

pub fn attr_i64<'a>(attrs: &[Attribute], name: &'a str, attr_name: &'a str) -> Result<i64, TokenStream>{
    let mut v: i64  = -1;
    for attr in attrs {
        if attr.path().is_ident(name) {
            let result = attr.parse_nested_meta(|m| {
                if m.path.is_ident(attr_name) {
                    let value: syn::LitInt = m.value()?.parse()?;
                    v = value.base10_parse::<i64>()?;
                    Ok(())
                }  else {
                    Err(m.error(format!("expected `{}`", attr_name)))
                }
            });

            if let Err(err) = result {
                return Err(err.to_compile_error().into());
            }
        }
    }
    Ok(v)
}

pub fn attr_string<'a>(attrs: &[Attribute], name: &'a str, attr_name: &'a str) -> Result<String, TokenStream>{
    let mut v: String  = String::new();
    for attr in attrs {
        if attr.path().is_ident(name) {
            let result = attr.parse_nested_meta(|m| {
                if m.path.is_ident(attr_name) {
                    let value: syn::LitStr = m.value()?.parse()?;
                    v = value.value();
                    Ok(())
                }  else {
                    Err(m.error(format!("expected `{}`", attr_name)))
                }
            });

            if let Err(err) = result {
                return Err(err.to_compile_error().into());
            }
        }
    }
    Ok(v)
}