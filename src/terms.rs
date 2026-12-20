use crate::types::{self, Signature, Type};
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
        Term::Var(Variable {
            name: name.into(),
            ty,
        })
    }

    pub fn constant(name: &str, ty: Type) -> Self {
        Term::Const(name.into(), ty)
    }

    pub fn app(function: Term, argument: Term) -> Self {
        Term::App(Rc::new(function), Rc::new(argument))
    }

    pub fn abs(variable: Variable, body: Term) -> Self {
        Term::Abs(variable, Rc::new(body))
    }

    pub fn as_app(&self) -> Option<(&Term, &Term)> {
        match self {
            Term::App(f, x) => Some((f, x)),
            _ => None,
        }
    }

    pub fn as_abs(&self) -> Option<(&Variable, &Term)> {
        match self {
            Term::Abs(v, body) => Some((v, body)),
            _ => None,
        }
    }

    pub fn as_var(&self) -> Option<&Variable> {
        match self {
            Term::Var(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_const(&self) -> Option<(&str, &Type)> {
        match self {
            Term::Const(name, ty) => Some((name, ty)),
            _ => None,
        }
    }

    pub fn type_of(&self, sig: &Signature) -> Result<Type, String> {
        match self {
            Term::Var(v) => if sig.well_formed(&v.ty) { Ok(v.ty.clone()) } else {Err("Malformed Variable Type".into())},
            Term::Const(name, ty) => {
                let general = sig.lookup_constant(name)
                .ok_or("Undeclared constant")?;

                if sig.well_formed(ty) && ty.is_instance_of(general) {
                Ok(ty.clone())
                } else {
                    Err("Invalid constant type".into())
                }
            }
            Term::App(f, x) => {
            let ftype = f.type_of(sig)?;
            let xtype = x.type_of(sig)?;

            let (domain, codomain) = ftype.as_function()
                .ok_or("Expected a function")?;

            if domain == &xtype {
                Ok(codomain.clone())
            } else {
                Err("Argument type mismatch".into())
            }
        }
            ,
            Term::Abs(v, body) => {
                if !sig.well_formed(&v.ty) {
                    return Err("Malformed binder type".into());
                }

                let body_type = body.type_of(sig)?;
                Ok(Type::function(v.ty.clone(), body_type))
            },
        }
    }
}