mod text_format;
mod csv_format;
mod format;

mod bin_format;

use proc_macro::{TokenStream};
use quote::{quote};
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Delimited)]
pub fn delimited(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let expanded = quote! {
        impl Delimited for #name {
            fn delimiter(&self) -> String {
                "hello".to_string()
            }
        }
    };
    TokenStream::from(expanded)
}

#[proc_macro_derive(TextMarshal, attributes(pos, text))]
pub fn derive_text_marshal(input: TokenStream) -> TokenStream {
    text_format::derive_marshal(input)
}

#[proc_macro_derive(TextUnmarshal, attributes(pos, text))]
pub fn derive_text_unmarshal(input: TokenStream) -> TokenStream {
    text_format::derive_unmarshal(input)
}

#[proc_macro_derive(CsvHeader, attributes(pos, csv))]
pub fn derive_csv_header(input: TokenStream) -> TokenStream {
    csv_format::derive_header(input)
}

#[proc_macro_derive(CsvMarshal, attributes(pos, csv))]
pub fn derive_csv_marshal(input: TokenStream) -> TokenStream {
    csv_format::derive_marshal(input)
}

#[proc_macro_derive(CsvUnmarshal, attributes(pos, csv))]
pub fn derive_csv_unmarshal(input: TokenStream) -> TokenStream {
    csv_format::derive_unmarshal(input)
}
#[proc_macro_derive(BinMarshal, attributes(pos))]
pub fn derive_bin_marshal(input: TokenStream) -> TokenStream{
    bin_format::derive_marshal(input)
}

#[proc_macro_derive(BinUnmarshal, attributes(pos))]
pub fn derive_bin_unmarshal(input: TokenStream) -> TokenStream{
    bin_format::derive_unmarshal(input)
}