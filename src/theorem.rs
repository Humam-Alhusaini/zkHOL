use crate::terms::{Term, Variable};
use crate::types::Signature;
use std::collections::HashMap;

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

// Set union modulo alpha-equivalence.
fn union(xs: &[Term], ys: &[Term]) -> Vec<Term> {
    todo!()
}

// Remove a hypothesis modulo alpha-equivalence.
fn remove(xs: &[Term], t: &Term) -> Vec<Term> {
    todo!()
}

// ---------- REFL
// ⊢ t = t

pub fn refl(t: Term, sig: &Signature) -> Result<Theorem, String> {
    todo!()
}

// Γ ⊢ a = b    Δ ⊢ b = c
// ----------------------- TRANS
//      Γ ∪ Δ ⊢ a = c

pub fn trans(
    first: &Theorem,
    second: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    todo!()
}

// ---------------------- BETA
// ⊢ (λx. t) u = t[x ↦ u]

pub fn beta(t: Term, sig: &Signature) -> Result<Theorem, String> {
    todo!()
}

// -------- ASSUME
// {p} ⊢ p

pub fn assume(p: Term, sig: &Signature) -> Result<Theorem, String> {
    todo!()
}

// Γ ⊢ p = q    Δ ⊢ p
// ------------------- EQ_MP
//     Γ ∪ Δ ⊢ q

pub fn eq_mp(
    equality: &Theorem,
    premise: &Theorem,
) -> Result<Theorem, String> {
    todo!()
}

//       Γ ⊢ p       Δ ⊢ q
// -------------------------------- DEDUCT_ANTISYM
// (Γ ∖ {q}) ∪ (Δ ∖ {p}) ⊢ p = q

pub fn deduct_antisym(
    first: &Theorem,
    second: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    todo!()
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
    todo!()
}

// Γ ⊢ f = g    Δ ⊢ x = y
// ----------------------- MK_COMB
//    Γ ∪ Δ ⊢ f x = g y

pub fn mk_comb(
    functions: &Theorem,
    arguments: &Theorem,
    sig: &Signature,
) -> Result<Theorem, String> {
    todo!()
}