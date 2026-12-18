use crate::path::*;

pub trait Route {
    type Path: Path;
    fn new(path: Self::Path) -> Self;
    fn get_path(&self) -> &Self::Path;
}

pub struct UsersRoute {
    path: Users,
}
impl Route for UsersRoute {
    type Path = Users;
    fn new(path: Self::Path) -> Self {
        Self { path }
    }
    fn get_path(&self) -> &Self::Path {
        &self.path
    }
}

pub struct SpecificUserRoute {
    path: UserId,
}
impl Route for SpecificUserRoute {
    type Path = UserId;
    fn new(path: Self::Path) -> Self {
        Self { path }
    }
    fn get_path(&self) -> &Self::Path {
        &self.path
    }
}

pub struct RootRoute {
    path: PathRoot,
}
impl Route for RootRoute {
    type Path = PathRoot;
    fn new(path: Self::Path) -> Self {
        Self { path }
    }
    fn get_path(&self) -> &Self::Path {
        &self.path
    }
}

pub struct TestRoute {
    path: UserId4,
}
impl Route for TestRoute {
    type Path = UserId4;
    fn new(path: Self::Path) -> Self {
        Self { path }
    }
    fn get_path(&self) -> &Self::Path {
        &self.path
    }
}
