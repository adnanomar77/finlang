(** FinLang Determinism - M4. First mechanized theorem. *)
From Stdlib Require Import Arith Bool String List.
Import ListNotations.
Require Import Syntax Typing Semantics.

Theorem step_deterministic : forall S e S1 e1 S2 e2,
    step S e S1 e1 ->
    step S e S2 e2 ->
    S1 = S2 /\ e1 = e2.
Proof.
  intros S e S1 e1 S2 e2 H1 H2.
  inversion H1; subst; clear H1;
    inversion H2; subst; clear H2;
    try discriminate;
    try congruence;
    try reflexivity;
    try (split; reflexivity);
    try (split; [reflexivity | reflexivity]);
    try (split; [reflexivity | discriminate]);
    try (split; [discriminate | reflexivity]);
    try (split; [reflexivity | congruence]);
    try (split; [congruence | reflexivity]);
    try (split; congruence).
Qed.
