use crate::types::{self, Signature, Type};
use std::collections::HashSet;
use std::hash::Hash;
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
            Term::Var(v) => {
                if sig.well_formed(&v.ty) {
                    Ok(v.ty.clone())
                } else {
                    Err("Malformed Variable Type".into())
                }
            }
            Term::Const(name, ty) => {
                let general = sig.lookup_constant(name).ok_or("Undeclared constant")?;

                if sig.well_formed(ty) && ty.is_instance_of(general) {
                    Ok(ty.clone())
                } else {
                    Err("Invalid constant type".into())
                }
            }
            Term::App(f, x) => {
                let ftype = f.type_of(sig)?;
                let xtype = x.type_of(sig)?;

                let (domain, codomain) = ftype.as_function().ok_or("Expected a function")?;

                if domain == &xtype {
                    Ok(codomain.clone())
                } else {
                    Err("Argument type mismatch".into())
                }
            }
            Term::Abs(v, body) => {
                if !sig.well_formed(&v.ty) {
                    return Err("Malformed binder type".into());
                }

                let body_type = body.type_of(sig)?;
                Ok(Type::function(v.ty.clone(), body_type))
            }
        }
    }

    pub fn free_vars(&self) -> HashSet<Variable> {
        match self {
            Term::Var(v) => HashSet::from([v.clone()]),
            Term::Const(_, _) => HashSet::new(),

            Term::App(f, x) => {
                let mut vars = f.free_vars();
                vars.extend(x.free_vars());
                vars
            }

            Term::Abs(v, body) => {
                let mut vars = body.free_vars();
                vars.remove(v);
                vars
            }
        }
    }

    pub fn is_free(&self, var: &Variable) -> bool {
        match self {
            Term::Var(v) => v == var,
            Term::Const(_, _) => false,
            Term::App(f, x) => f.is_free(var) || x.is_free(var),
            Term::Abs(v, body) => v != var && body.is_free(var),
        }
    }

    pub fn is_closed(&self) -> bool {
        self.free_vars().is_empty()
    }

    pub fn type_vars(&self) -> HashSet<String> {
        match self {
            Term::Var(v) => v.ty.type_vars(),
            Term::Const(_, ty) => ty.type_vars(),

            Term::App(f, x) => {
                let mut vars = f.type_vars();
                vars.extend(x.type_vars());
                vars
            }

            Term::Abs(v, body) => {
                let mut vars = body.type_vars();
                vars.extend(v.ty.type_vars());
                vars
            }
        }
    }

    pub fn alpha_eq(&self, other: &Term) -> bool {
        self.alpha_eq_aux(other, &mut Vec::new())
    }

    fn alpha_eq_aux(&self, other: &Term, env: &mut Vec<(Variable, Variable)>) -> bool {
        match (self, other) {
            (Term::Var(x), Term::Var(y)) => {
                let left = env.iter().rposition(|(v, _)| v == x);
                let right = env.iter().rposition(|(_, v)| v == y);

                match (left, right) {
                    (Some(i), Some(j)) => i == j,
                    (None, None) => x == y,
                    _ => false,
                }
            }

            (Term::Const(c, t), Term::Const(d, u)) => c == d && t == u,

            (Term::App(f, x), Term::App(g, y)) => f.alpha_eq_aux(g, env) && x.alpha_eq_aux(y, env),

            (Term::Abs(x, a), Term::Abs(y, b)) => {
                if x.ty != y.ty {
                    return false;
                }

                env.push((x.clone(), y.clone()));
                let result = a.alpha_eq_aux(b, env);
                env.pop();

                result
            }

            _ => false,
        }
    }

    pub fn mk_eq(lhs: Term, rhs: Term, sig: &Signature) -> Result<Term, String> {
        let ty = lhs.type_of(sig)?;

        if ty != rhs.type_of(sig)? {
            return Err("Equality type mismatch".into());
        }

        let eq_type = Type::function(ty.clone(), Type::function(ty, Type::bool()));

        let eq = Term::constant("=", eq_type);
        let result = Term::app(Term::app(eq, lhs), rhs);

        result.type_of(sig)?;
        Ok(result)
    }

    pub fn as_eq(&self) -> Option<(&Term, &Term)> {
        let (f, rhs) = self.as_app()?;
        let (eq, lhs) = f.as_app()?;
        let (name, _) = eq.as_const()?;

        if name == "=" { Some((lhs, rhs)) } else { None }
    }

    pub fn is_bool(&self, sig: &Signature) -> bool {
        self.type_of(sig).is_ok_and(|ty| ty.is_bool())
    }
}
