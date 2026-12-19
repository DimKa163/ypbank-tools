use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};
use crate::format::{fields, FieldOrder, get_ordered_fields};
pub fn derive_marshal(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let fields = match fields(&input.data, &name) {
        Ok(f) => f,
        Err(e) => {
            return e
        }
    };
    let ordered_field: Vec<FieldOrder> = match get_ordered_fields(fields) {
        Ok(f) => f,
        Err(e) => {
            return e
        }
    };
    let mut quots: Vec<proc_macro2::TokenStream> = Vec::new();
    for (_, field) in ordered_field.iter().enumerate() {
        let name = &field.name;
        match field.ty.clone() {
            syn::Type::Path(syn::TypePath { path, .. }) => {
                if let Some(seg) = path.segments.last() {
                    match seg.ident.to_string().as_str() {
                        //todo add primitives
                        "String" => {
                            quots.push(quote! {
                                written += w.write_string(self.#name.as_str())?;
                             });
                        },
                        _ => {
                            quots.push(quote! {
                                written += self.#name.marshal(w)?;
                             });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let result = quote! {
        impl<W: Write> BinMarshaller<W> for #name {
            fn marshal(&self, w: &mut BinaryWriter<W>) -> Result<usize, Box<dyn Error>> {
                let mut written = 0;
                 #(#quots)*
                Ok(written)
            }
        }
    };
    TokenStream::from(result)
}


pub fn derive_unmarshal(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let fields = match fields(&input.data, &name) {
        Ok(f) => f,
        Err(e) => {
            return e
        }
    };
    let ordered_field: Vec<FieldOrder> = match get_ordered_fields(fields) {
        Ok(f) => f,
        Err(e) => {
            return e
        }
    };
    let mut quots: Vec<proc_macro2::TokenStream> = Vec::new();
    for field in ordered_field.iter() {
        let name = &field.name;
        match field.ty.clone() {
            syn::Type::Path(syn::TypePath { path, .. }) => {
                if let Some(seg) = path.segments.last() {
                    let ident = &seg.ident;
                    let ty_name = ident.to_string();
                    match ty_name.as_str() {
                        //add primitives
                        "String" => {
                            quots.push(quote! {
                                self.#name = reader.read_string()?;
                             });
                        },
                        _ => {
                            quots.push(quote! {
                                 BinUnmarshaller::unmarshal(&mut self.#name, reader)?;
                             });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let result = quote! {
        impl<R: Read> BinUnmarshaller<R> for #name {
            fn unmarshal(&mut self, reader: &mut BinaryReader<R>) -> Result<usize, Box<dyn Error>> {
                let mut read = 0;
                 #(#quots)*
                Ok(read)
            }
        }
    };
    TokenStream::from(result)
}