use crate::terms::{Term, Variable};
use crate::types::Signature;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Theorem {
    lhs: Term,
    rhs: Term,
}

impl Theorem {
    pub fn lhs(&self) -> &Term {
        &self.lhs
    }

    pub fn rhs(&self) -> &Term {
        &self.rhs
    }
}

pub fn refl(t: Term, sig: &Signature) -> Result<Theorem, String> {
    t.type_of(sig)?;

    Ok(Theorem {
        lhs: t.clone(),
        rhs: t,
    })
}

pub fn trans(first: &Theorem, second: &Theorem) -> Result<Theorem, String> {
    if first.rhs.alpha_eq(&second.lhs) {
        Ok(Theorem {
            lhs: first.lhs.clone(),
            rhs: second.rhs.clone(),
        })
    } else {
        Err("Intermediate terms do not match".into())
    }
}

pub fn beta(t: Term, sig: &Signature) -> Result<Theorem, String> {
    t.type_of(sig)?;

    let (func, arg) = t.as_app().ok_or("Expected application")?;
    let (binder, body) = func.as_abs().ok_or("Expected abstraction")?;

    let subst = HashMap::from([(binder.clone(), arg.clone())]);
    let newt = body.substitute(&subst, sig)?;

    Ok(Theorem { lhs: t, rhs: newt })
}
