# تنفيذ متطلبات FinLang

هذه النسخة تدمج المتطلبات في خط التنفيذ الفعلي، ولا تعتبر الميزة منفذة ما لم تمر عبر parser وtype checker وruntime/VM والاختبارات.

## ما تم تنفيذه

1. **الأنواع المالية:** `Money` بتمثيل `i128` للوحدات الصغرى، عملة ومقياس صريحان، checked arithmetic، تحويلات وأساليب تقريب محمية من overflow، وتاريخ ووقت typed مع تحقق leap year وtimezone.
2. **دمج Money في اللغة:** الصيغة `money(1025, USD, 2)` مدعومة في AST وTyped AST وtype checker وInterpreter وbytecode وVM. يمنع type checker خلط العملات أو المقاييس، وتثبت الاختبارات تطابق Interpreter وVM.
3. **محرك القواعد:** predicates مركبة مع DNF/قيود satisfiability وتمييز overlap وconflict وshadowing وunreachable وimpossible بدل اعتبار كل تداخل عدم وصول.
4. **تنفيذ الإجراءات:** SetCategory وAddFlag وExclude تغير Transaction فعليًا. نموذج المعاملة موحد ويحتوي العملة والتاريخ ومعرف التاجر والعلامات وحالة الاستبعاد.
5. **Grammar القواعد:** tokenizer يدعم النصوص المقتبسة والأقواس، وAND/OR/NOT، وmerchant وamount وcurrency وcategory، مع أخطاء line/column واقتراحات. توجد اختبارات للنصوص متعددة الكلمات والعملات والاستبعاد.
6. **التدقيق:** AuditRecord يستخدم canonical length-delimited serialization، ويثبت hashes للقواعد والإدخال والإخراج والسجل، ووقت تنفيذ صريح، وسلسلة previous_hash. التنفيذ الفعلي يسجل الإجراءات والمخرجات ويُختبر ضد tampering وإعادة الإنتاج.
7. **الحوكمة الإنتاجية:** ApprovalAuthority يفصل principal/role عن credential، ولا تسمح إلا أدوار Owner وCompliance بالاعتماد. التوقيع Ed25519 فعلي وقابل للتحقق بالمفتاح العام، ومقارنة RulePack تعتمد محتوى القواعد وcontent hash، وفترات الصلاحية تستخدم `financial::Date` typed.
8. **الأنماط:** duplicate detection يراعي التاريخ والعملة ومعرف التاجر، وتغير التوزيع يستخدم ترتيبًا canonical حسب transaction ID، فلا يتأثر بترتيب الإدخال.
9. **Conformance:** يقارن القيمة والحالة والأخطاء، ويحفظ trace root للـVM، بدل مقارنة القيمة النهائية فقط.
10. **CLI:** `validate` و`run-rules` يستخدمان نفس parser ومحرك القواعد. `run-rules` يتطلب `--executed-at` ويدعم `--currency` و`--date` و`--merchant-id` و`--flag`.
11. **Diagnostics:** أخطاء parser وtype checker تتضمن موقع أول token، وأخطاء lexer تتضمن موقعها الأصلي.

## الاختبارات والبوابات

تم تشغيل البوابات التالية بعد آخر تعديل:

```text
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

وتشمل الاختبارات unit وintegration وproperty وVM وconformance وgrammar وgovernance وMoney. يجب إعادة تشغيلها بعد أي تعديل لاحق قبل إصدار الأرشيف.

## إصدار 0.2.0

تم رفع حزم `finlang-core` و`finlang` إلى `0.2.0`. قبل النشر، يجب تنفيذ `cargo package -p finlang-core --locked` ثم نشر النواة إلى crates.io، وبعد نجاحها نشر `finlang`. النشر إلى PyPI غير منطبق على Rust؛ يحتاج إلى binding Python منفصل باستخدام PyO3 وmaturin.

## التشغيل

```text
cargo run -p finlang -- validate examples/retail.rules
cargo run -p finlang -- run-rules examples/retail.rules \
  --id TX-1024 --merchant TESCO --amount 2500 \
  --currency USD --executed-at 2027-01-01T00:00:00+00:00
```

## صيغة قواعد المعاملات

```text
version 1.0
rule groceries priority 100 when merchant contains "Carrefour Market" or currency EUR then category Groceries and flag Supermarket and exclude
```

لا توجد قواعد افتراضية ولا تحويل للأسطر إلى قواعد وهمية؛ السطر غير المكتمل أو الشرط غير الصالح يوقف التحقق برسالة دقيقة.
