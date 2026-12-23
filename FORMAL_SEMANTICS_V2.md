# FinLang Formal Semantics (finlang-0.2)

**Status:** Normative specification. Basis for Coq mechanization.

## 1. AST (src/ast.rs)
Values: n:Nat | m:Int×Currency×Nat | b:Bool | closure | () | Oracle | Verified | Loan
Types: Money{c,s} | Amount{c,k} | LinearAsset | Account | Oracle(c,f) | Verified(c,p,f) | Unit | Bool | Function{τ*,τ} | Loan{id}
Expr: Int, Money, Bool, Function, Call, PolicyDef, Binary, If, Transfer, Mint, OracleRead, Validate, ToAmount, UnsafeAssumeTrusted, Let, Var, CreateLoan, Repay, PriceUpdate, Liquidate
State: {balances, assets, receivables, debts, collaterals, loan_status, required_ratio, asset_value}

## 2. Typing (selected)
T-Transfer: x↦LinearAsset∈Γ.linear ⟹ Γ⊢Transfer{a,b,x}:Unit (consumes x)
T-Validate: Γ⊢o:Oracle(c,f) ⟹ Γ⊢Validate{o,p}:Verified(c,p,f)
T-ToAmount: Γ⊢v:Verified(c,p,f) ⟹ Γ⊢ToAmount{v}:Amount{c,FromVerified(p,f)}

## 3. Semantics
⟨S,e⟩→⟨S',e'⟩
E-Add: Binary(Add,m1,m2)→Money{c,m1+m2,s} (no overflow)
E-Transfer: S.balances[a]≥n ⟹ ⟨S,Transfer{a,b,n}⟩→⟨S[a-=n,b+=n],Unit⟩
E-Mint: ⟨S,Mint{a,n}⟩→⟨S[balances[a]+=n],Unit⟩
E-OracleRead: queue=q·v ⟹ ⟨S,OracleRead{f}⟩→⟨S,Oracle(c,f,v)⟩

## 4. Theorems (statements; not yet mechanized)
Determinism: ⟨S,e⟩→⟨S1,e1⟩ ∧ ⟨S,e⟩→⟨S2,e2⟩ ⟹ S1=S2 ∧ e1=e2
Progress: Γ⊢e:τ ∧ Γ⊢S ok ⟹ value ∨ step ∨ stuck
Preservation: step preserves typing + state ok
Atomicity: errors leave S unchanged (cloned)

## 5. Coq plan
coq/FinLang/{Syntax,State,Typing,Semantics,Linear,Oracle,Determinism,Progress,Preservation,FinancialInvariants}.v
Milestones: M1 Syntax+State, M2 Typing, M3 Semantics, M4 Determinism, M5 Progress, M6 Preservation
