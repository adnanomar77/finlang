(** FinLang Substitution - Phase B2.2. With ELet (partial alpha-conversion note). *)
From Stdlib Require Import Arith Bool String List.
Import ListNotations.
Require Import Syntax Typing Semantics Preservation.

Lemma has_type_vars_ext : forall env1 env2 e τ,
  (forall x, lookup x (vars env1) = lookup x (vars env2)) ->
  linear env1 = linear env2 ->
  policies env1 = policies env2 ->
  has_type env1 e τ ->
  has_type env2 e τ.
Proof.
  intros env1 env2 e τ Hvars Hlin Hpol HT.
  revert env2 Hvars Hlin Hpol.
  induction HT; intros env2' Hvars' Hlin' Hpol'.
  - apply T_Unit.
  - apply T_Int.
  - apply T_Money.
  - apply T_Bool.
  - apply T_Add; [apply IHHT1 | apply IHHT2]; assumption.
  - apply T_Sub; [apply IHHT1 | apply IHHT2]; assumption.
  - apply T_Mul; [apply IHHT1 | apply IHHT2]; assumption.
  - apply T_Div; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Cmp_Lt; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Cmp_Gt; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Cmp_Le; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Cmp_Ge; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Cmp_Eq; [apply IHHT1 | apply IHHT2]; assumption.
  - apply T_If; [apply IHHT1 | apply IHHT2 | apply IHHT3]; assumption.
  - apply T_Let with (t1 := t1).
    + rewrite <- Hvars'. assumption.
    + apply IHHT1; assumption.
    + eapply IHHT2.
      * intros z. simpl. destruct (String.eqb z x) eqn:Ez.
        -- reflexivity.
        -- apply Hvars'.
      * simpl. exact Hlin'.
      * simpl. exact Hpol'.
  - apply T_Var_Vars. rewrite <- Hvars'. exact H.
  - apply T_Var_Linear. rewrite <- Hlin'. exact H.
  - eapply T_Transfer. rewrite <- Hlin'. exact H.
  - eapply T_Mint. apply IHHT; assumption.
  - apply T_OracleRead.
  - apply T_Validate. apply IHHT; assumption.
  - apply T_ToAmount. apply IHHT; assumption.
  - apply T_Function. apply IHHT; assumption.
  - apply T_Call. apply IHHT; assumption.
  - apply T_CreateLoan; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Repay; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_PriceUpdate; [apply IHHT1 | apply IHHT2]; assumption.
  - eapply T_Liquidate. apply IHHT; assumption.
  - apply T_PolicyDef; [apply IHHT1 | apply IHHT2]; assumption.
Qed.

Lemma lookup_swap : forall x y τx τy l z,
  x <> y ->
  lookup z ((y, τy) :: (x, τx) :: l) = lookup z ((x, τx) :: (y, τy) :: l).
Proof.
  intros x y τx τy l z Hneq.
  destruct (String.eqb z y) eqn:Ez_y.
  - apply String.eqb_eq in Ez_y. subst z.
    destruct (String.eqb y x) eqn:Exy.
    + apply String.eqb_eq in Exy. subst. contradiction.
    + simpl. rewrite String.eqb_refl. rewrite Exy. simpl. reflexivity.
  - destruct (String.eqb z x) eqn:Ez_x.
    + apply String.eqb_eq in Ez_x. subst z.
      destruct (String.eqb x y) eqn:Exy.
      * apply String.eqb_eq in Exy. subst. contradiction.
      * simpl. rewrite String.eqb_refl. rewrite Exy. simpl. reflexivity.
    + simpl. rewrite Ez_y. rewrite Ez_x. simpl. reflexivity.
Qed.

Inductive subst_frag : Expr -> Prop :=
  | SF_int : forall n, subst_frag (EInt n)
  | SF_money : forall m c s, subst_frag (EMoney m c s)
  | SF_bool : forall b, subst_frag (EBool b)
  | SF_unit : subst_frag EUnit
  | SF_var : forall y, subst_frag (EVar y)
  | SF_binop : forall op e1 e2, subst_frag e1 -> subst_frag e2 ->
      subst_frag (EBinary op e1 e2)
  | SF_if : forall econd e1 e2, subst_frag econd -> subst_frag e1 -> subst_frag e2 ->
      subst_frag (EIf econd e1 e2)
  | SF_let : forall y val body, subst_frag val -> subst_frag body ->
      subst_frag (ELet y val body).

Lemma subst_preserves_subst_frag : forall env x v e τ τv,
    has_type env v τv ->
    lookup x (linear env) = None ->
    subst_frag e ->
    has_type (mkEnv ((x, τv) :: vars env) (linear env) (policies env)) e τ ->
    has_type env (subst_expr x v e) τ.
Proof.
  intros env x v e τ τv Hv Hnotlin HF HT.
  revert env x v τ τv Hv Hnotlin HT.
  induction HF; intros env x v τ τv Hv Hnotlin HT.
  - simpl. inversion HT; subst. apply T_Int.
  - simpl. inversion HT; subst. apply T_Money.
  - simpl. inversion HT; subst. apply T_Bool.
  - simpl. inversion HT; subst. apply T_Unit.
  - (* SF_var *)
    destruct (String.eqb x y) eqn:Exy.
    + apply String.eqb_eq in Exy. subst y.
      inversion HT; subst; clear HT.
      * match goal with
        | H : lookup x (vars _) = Some _ |- _ =>
            simpl in H; rewrite String.eqb_refl in H; simpl in H;
            injection H as Heq; subst
        end.
        simpl. rewrite String.eqb_refl. simpl. exact Hv.
      * match goal with
        | H : lookup x (linear _) = Some _ |- _ =>
            simpl in H; rewrite Hnotlin in H; discriminate
        end.
    + inversion HT; subst; clear HT.
      * match goal with
        | H : lookup y (vars _) = Some _ |- _ =>
            simpl in H; destruct (String.eqb y x) eqn:Eyx; [ exfalso; apply String.eqb_eq in Eyx; subst y; rewrite String.eqb_refl in Exy; discriminate | simpl; rewrite Exy; apply T_Var_Vars; exact H ]
        end.
      * match goal with
        | H : lookup y (linear _) = Some _ |- _ =>
            simpl in H; simpl; rewrite Exy; apply T_Var_Linear; exact H
        end.
  - (* SF_binop *)
    simpl. destruct op; inversion HT; subst.
    + apply T_Add; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + apply T_Sub; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + apply T_Mul; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + apply T_Div; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + eapply T_Cmp_Lt; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + eapply T_Cmp_Gt; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + eapply T_Cmp_Le; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + eapply T_Cmp_Ge; [eapply IHHF1 | eapply IHHF2]; eassumption.
    + eapply T_Cmp_Eq; [eapply IHHF1 | eapply IHHF2]; eassumption.
  - (* SF_if *)
    simpl. inversion HT; subst.
    apply T_If.
    + eapply IHHF1; eassumption.
    + eapply IHHF2; eassumption.
    + eapply IHHF3; eassumption.
  - (* SF_let *)
    simpl. destruct (String.eqb x y) eqn:Exy.
    + (* x = y: impossible with T_Let freshness *)
      apply String.eqb_eq in Exy. subst y.
      inversion HT; subst; clear HT.
      exfalso.
      match goal with
      | H : lookup x (vars (mkEnv ((x, τv) :: vars env) _ _)) = None |- _ =>
          cbn [vars] in H; cbn [lookup] in H;
          rewrite String.eqb_refl in H; discriminate
      end.
    + (* x ≠ y *)
      inversion HT; subst; clear HT.
      eapply T_Let.
      * (* freshness of y in env *)
        match goal with
        | H : lookup y (vars (mkEnv ((x, τv) :: vars env) _ _)) = None |- lookup y (vars env) = None =>
            cbn [vars] in H; cbn [lookup] in H;
            destruct (String.eqb y x) eqn:Eyx; [ exfalso; apply String.eqb_eq in Eyx; subst y; rewrite String.eqb_refl in Exy; discriminate | exact H ]
        end.
      * (* val *) eapply IHHF1; [exact Hv | exact Hnotlin | eassumption].
      * (* body *)
        eapply IHHF2 with (τv := τv).
        -- (* weakening of v by y — requires alpha-conversion for full generality *)
           admit.
        -- exact Hnotlin.
        -- eapply has_type_vars_ext with (env1 := mkEnv ((y, t1) :: (x, τv) :: vars env) (linear env) (policies env)).
           ++ intros z. apply lookup_swap.
              intro Heq. subst y. rewrite String.eqb_refl in Exy. discriminate.
           ++ reflexivity.
           ++ reflexivity.
           ++ eassumption.
Admitted.








