use std::any::Any;
use std::error::Error;

pub enum Format {
    Text,
    Csv,
    Binary,
}

pub trait Reader<T: Any> {
    fn read_all(&mut self) -> Result<Vec<T>, Box<dyn Error>>;
}

pub trait Writer<T: Any> {
    fn write_all(&mut self, value: &[T]) -> Result<usize, Box<dyn Error>>;
}
