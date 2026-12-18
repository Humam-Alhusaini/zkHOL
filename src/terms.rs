use crate::types::Type;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Variable {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Term {
    Var(Variable),
    Const(String, Type),
    App(Rc<Term>, Rc<Term>),
    Abs(Variable, Rc<Term>),
}

impl Term {
    pub fn var(name: &str, ty: Type) -> Self {
        todo!()
    }

    pub fn constant(name: &str, ty: Type) -> Self {
        todo!()
    }

    pub fn app(function: Term, argument: Term) -> Self {
        todo!()
    }

    pub fn abs(variable: Variable, body: Term) -> Self {
        todo!()
    }

    pub fn as_app(&self) -> Option<(&Term, &Term)> {
        todo!()
    }

    pub fn as_abs(&self) -> Option<(&Variable, &Term)> {
        todo!()
    }

    pub fn as_var(&self) -> Option<&Variable> {
        todo!()
    }

    pub fn as_const(&self) -> Option<(&str, &Type)> {
        todo!()
    }
}