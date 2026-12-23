use crate::terms::{Term, Variable};
use crate::types::Signature;
use std::collections::{HashMap, vec_deque};

#[derive(Debug, Clone)]
pub struct Theorem {
    hypotheses: Vec<Term>,
    conclusion: Term,
}

impl Theorem {
    pub fn hypotheses(&self) -> &[Term] {
        &self.hypotheses
    }

    pub fn conclusion(&self) -> &Term {
        &self.conclusion
    }
}

fn union(xs: &[Term], ys: &[Term]) -> Vec<Term> {
    let mut result = Vec::new();

    for t in xs.iter().chain(ys) {
        if !result.iter().any(|x: &Term| x.alpha_eq(t)) {
            result.push(t.clone());
        }
    }

    result
}

fn remove(xs: &[Term], t: &Term) -> Vec<Term> {
    xs.iter()
        .filter(|x| !x.alpha_eq(t))
        .cloned()
        .collect()
}

// ---------- REFL
// ⊢ t = t

pub fn refl(t: Term, sig: &Signature) -> Result<Theorem, String> {
    let term = Term::mk_eq(t.clone(), t, sig)?;

    Ok(Theorem {
        hypotheses: vec![],
        conclusion: term,
    })
}

// Γ ⊢ a = b    Δ ⊢ b = c
// ----------------------- TRANS
//      Γ ∪ Δ ⊢ a = c

pub fn trans(
    first: &Theorem,
    second: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    let (a, b1) = first.conclusion.as_eq().ok_or("Expected equality")?;
    let (b2, c) = second.conclusion.as_eq().ok_or("Expected equality")?;

    if !b1.alpha_eq(b2) {
        return Err("Intermediate terms do not match".into());
    }

    Ok(Theorem {
        hypotheses: union(&first.hypotheses, &second.hypotheses),
        conclusion: Term::mk_eq(a.clone(), c.clone(), sig)?,
    })
}


// ---------------------- BETA
// ⊢ (λx. t) u = t[x ↦ u]

pub fn beta(t: Term, sig: &Signature) -> Result<Theorem, String> {
    let (func, param) = t.as_app().ok_or("Expected application")?;
    let (binder, body) = func.as_abs().ok_or("Expected abstraction")?;

    let subst = HashMap::from([(binder.clone(), param.clone())]);
    let reduced = body.substitute(&subst, sig)?;

    Ok(Theorem {
        hypotheses: vec![],
        conclusion: Term::mk_eq(t, reduced, sig)?,
    })
}

// -------- ASSUME
// {p} ⊢ p

pub fn assume(p: Term, sig: &Signature) -> Result<Theorem, String> {
    if !p.is_bool(sig) {
        return Err("Expected proposition".into());
    }

    Ok(Theorem {
        hypotheses: vec![p.clone()],
        conclusion: p,
    })
}

// Γ ⊢ p = q    Δ ⊢ p
// ------------------- EQ_MP
//     Γ ∪ Δ ⊢ q

pub fn eq_mp(
    equality: &Theorem,
    premise: &Theorem,
) -> Result<Theorem, String> {
    let (p, q) = equality.conclusion.as_eq().ok_or("Expected equality")?;

    if !premise.conclusion.alpha_eq(p) {
        return Err("Premise does not match equality".into());
    }

    Ok(Theorem {
        hypotheses: union(&equality.hypotheses, &premise.hypotheses),
        conclusion: q.clone(),
    })
}

//       Γ ⊢ p       Δ ⊢ q
// -------------------------------- DEDUCT_ANTISYM
// (Γ ∖ {q}) ∪ (Δ ∖ {p}) ⊢ p = q

pub fn deduct_antisym(
    first: &Theorem,
    second: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    let f1 = first.conclusion.clone();
    let f2 = second.conclusion.clone();

    Ok(Theorem {
        hypotheses: union(
            &remove(&first.hypotheses, &f2),
            &remove(&second.hypotheses, &f1),
        ),
        conclusion: Term::mk_eq(f1, f2, sig)?,
    })
}

//          Γ ⊢ a = b
// --------------------------- ABS
// Γ ⊢ (λx. a) = (λx. b)
//
// Side condition: x is not free in Γ.

pub fn abs(
    var: Variable,
    theorem: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    let (a, b) = theorem.conclusion.as_eq().ok_or("Expected equality")?;

    if theorem.hypotheses.iter().any(|h| h.is_free(&var)) {
        return Err("Variable occurs freely in hypotheses".into());
    }

    let lhs = Term::abs(var.clone(), a.clone());
    let rhs = Term::abs(var, b.clone());

    Ok(Theorem {
        hypotheses: theorem.hypotheses.clone(),
        conclusion: Term::mk_eq(lhs, rhs, sig)?,
    })
}

// Γ ⊢ f = g    Δ ⊢ x = y
// ----------------------- MK_COMB
//    Γ ∪ Δ ⊢ f x = g y

pub fn mk_comb(
    functions: &Theorem,
    arguments: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    let (f, g) = functions.conclusion.as_eq().ok_or("Expected function equality")?;
    let (x, y) = arguments.conclusion.as_eq().ok_or("Expected argument equality")?;

    Ok(Theorem {
        hypotheses: union(&functions.hypotheses, &arguments.hypotheses),
        conclusion: Term::mk_eq(
            Term::app(f.clone(), x.clone()),
            Term::app(g.clone(), y.clone()),
            sig,
        )?,
    })
}