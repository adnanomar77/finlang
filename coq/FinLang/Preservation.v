(** FinLang Preservation - M6 (arith + compare + if fragment). *)
From Stdlib Require Import Arith Bool String List.
Import ListNotations.
Require Import Syntax Typing Semantics Progress.

Inductive arith_frag : Expr -> Prop :=
  | AF_add : forall m1 m2 c s, arith_frag (EBinary Add (EMoney m1 c s) (EMoney m2 c s))
  | AF_sub : forall m1 m2 c s, m2 <= m1 -> arith_frag (EBinary Sub (EMoney m1 c s) (EMoney m2 c s))
  | AF_mul : forall m1 m2 c s, arith_frag (EBinary Mul (EMoney m1 c s) (EMoney m2 c s))
  | AF_div : forall m1 m2 c s, 1 <= m2 -> arith_frag (EBinary Div (EMoney m1 c s) (EMoney m2 c s))
  | AF_lt : forall m1 m2 c s, arith_frag (EBinary Lt (EMoney m1 c s) (EMoney m2 c s))
  | AF_gt : forall m1 m2 c s, arith_frag (EBinary Gt (EMoney m1 c s) (EMoney m2 c s))
  | AF_le : forall m1 m2 c s, arith_frag (EBinary Le (EMoney m1 c s) (EMoney m2 c s))
  | AF_ge : forall m1 m2 c s, arith_frag (EBinary Ge (EMoney m1 c s) (EMoney m2 c s))
  | AF_eq : forall m1 m2 c s, arith_frag (EBinary Eq (EMoney m1 c s) (EMoney m2 c s))
  | AF_if_true : forall e1 e2, arith_frag (EIf (EBool true) e1 e2)
  | AF_if_false : forall e1 e2, arith_frag (EIf (EBool false) e1 e2).

Theorem preservation_arith : forall S e S' e' τ,
    has_type env_empty e τ ->
    arith_frag e ->
    step S e S' e' ->
    has_type env_empty e' τ.
Proof.
  intros S e S' e' τ HT HF HS.
  destruct HF; inversion HS; subst; clear HS; inversion HT; subst; clear HT.
  all: try match goal with
           | H : has_type _ (EMoney _ _ _) (TMoney _ _) |- _ =>
               inversion H; subst; clear H
           end.
  all: try apply T_Money; try apply T_Bool; try assumption.
Qed.
