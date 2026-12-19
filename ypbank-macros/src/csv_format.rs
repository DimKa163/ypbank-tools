use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};
use crate::format::{attr_string, fields, FieldOrder, get_ordered_fields};

pub fn derive_header(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let mut separator = match attr_string(input.attrs.as_slice(), "csv", "sep") {
        Ok(v) => v,
        Err(e) => return e
    };
    if separator.len() == 0 {
        separator = ",".to_string();
    }
    if separator.len() == 0 {
        separator = ",".to_string();
    }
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
    for field in &ordered_field{
        let name = &field.name.to_string();
        let exp = quote! {
            cols.push(format!("{}", #name));
        };
        quots.push(exp)
    }
    let result = quote!{
        impl Header for #name {
            fn header(self) -> String {
                let mut cols = Vec::new();
                 #(#quots)*
                let mut header = cols.join(#separator);
                header.push_str("\n");
                header
            }
        }
    };
    TokenStream::from(result)
}

pub fn derive_marshal(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let mut separator = match attr_string(input.attrs.as_slice(), "csv", "sep") {
        Ok(v) => v,
        Err(e) => return e
    };
    if separator.len() == 0 {
        separator = ",".to_string();
    }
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
    for field in &ordered_field{
        let name = &field.name;
        let exp = quote! {
            values.push(format!("{}", self.#name));
        };
        quots.push(exp)
    }

    let for_quote = quote! {
        let mut values = Vec::new();
        #(#quots)*
    };
    let result = quote! {
        impl<W: Write> CsvMarshaller<W> for #name {
            fn marshal(&self, w: &mut W) -> Result<usize, Box<dyn Error>> {
                #for_quote
                let mut joined = values.join(#separator);
                joined.push_str("\n");
                let buf = joined.as_bytes();
                w.write_all(buf)?;
                Ok(buf.len())
            }
        }
    };
    TokenStream::from(result)
}

pub fn derive_unmarshal(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let mut separator = match attr_string(input.attrs.as_slice(), "csv", "sep") {
        Ok(v) => v,
        Err(e)=> return e
    };
    if separator.len() == 0 {
        separator = ",".to_string();
    }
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
    for (pos, field) in ordered_field.iter().enumerate() {
        let name = &field.name;
        match field.ty.clone() {
            syn::Type::Path(syn::TypePath { path, .. }) => {
                if let Some(seg) = path.segments.last() {
                    match seg.ident.to_string().as_str() {
                        //todo add primitives
                        "String" => {
                            quots.push(quote! {
                                self.#name = values[#pos].to_string();
                             });
                        },
                        "OpKind" => {
                            quots.push(quote! {
                                self.#name = OpKind::try_from(values[#pos])?;
                             });
                        }
                        "TransactionAmount" => {
                            quots.push(quote! {
                                self.#name = TransactionAmount::try_from(values[#pos])?;
                             });
                        },
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    let for_quote = quote! {
        #(#quots)*
    };
    let field_count = ordered_field.len();
    let result = quote! {
        impl<R: Read> CsvUnmarshaller<R> for #name {
            fn unmarshal(&mut self, r: &mut BufReader<R>) -> Result<usize, Box<dyn Error>>{
                let mut line = String::new();
                let read: usize = r.read_line(&mut line)?;
                if read == 0 {
                    return Ok(read)
                }
                let values = line.split(#separator).map(|x| x.trim()).collect::<Vec<&str>>();
                if values.len() != #field_count {
                    return Err(format!("Invalid number of fields provided: {}", values.len()).into());
                }
                #for_quote

                Ok(read)
            }
        }
    };
    TokenStream::from(result)
}