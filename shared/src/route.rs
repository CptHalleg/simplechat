use crate::path::*;

pub trait Route {
    type Path: Path;
    fn new(path: Self::Path) -> Self;
    fn get_path(&self) -> &Self::Path;
}
