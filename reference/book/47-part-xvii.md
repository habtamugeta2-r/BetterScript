# Part XVII — Editions forty-three to fifty-two: the exponential decade

Part XVI read sixteen ideas from outside the language and kept four. This part does something no
previous decade has done: it changes nothing a programmer writes, and it is still ten editions.

The subject is **the gate's own machinery**. At document 42.0 the book carries thirteen normative
test classes, sixteen guarantees at five evidence rungs, ten open registers and a conformance kit
that executes nine of the classes as separate programs. Nothing about that is wrong. It is,
however, *unaffordable*: the review's four proposals each extended the gate, the gate's classes each
carry their own oracle and their own vocabulary, and eight guarantees sit at a partial rung for the
same reason — no single class decides them.

So the decade's measure of progress is not new surface. It is the arithmetic of the gate, and the
arithmetic is exponential in both directions:

| Editions | Series | Starts | Ends | The rule |
| :--- | :--- | ---: | ---: | :--- |
| 43–46 | **the halving** | 13 classes | **1 class** | each edition merges every remaining pair, so the count of classes halves: 13 → 7 → 4 → 2 → 1 |
| 47–51 | **the doubling** | 1 guarantee mapped | **16 guarantees mapped** | each edition doubles the number of guarantees that one class decides: 1 → 2 → 4 → 8 → 16 |
| 52 | **the audit** | — | — | the arithmetic is checked, the residues are named, and the decade refuses to call mapping coverage |

Ten editions, one fix each, and the fix in each is chosen because the previous edition made it
possible. That is what makes it exponential rather than long: the series is not a list of ten
improvements, it is four halvings on top of five doublings, and the last of them is only expressible
because the first one happened.

**What the decade refuses to do, at the outset.** It adds no construct, no annotation, no guarantee
and no diagnostic — R11's moratorium is untouched, and Appendix S verifies that the surface census
still reads 48 attributes and 42 parameter keys at the end of the decade. It changes no invariant
(L1 holds: nothing here weakens I1–I15). And it claims no coverage: merging the classes that would
adjudicate a guarantee is not adjudicating it. Every guarantee ends the decade at exactly the rung it
entered it, and §84 is written to make that unmissable.

# Chapter 81. The arithmetic and the discipline

## 81.1 Two series, one argument

An edition that halves the number of classes looks, from outside, like bookkeeping. The argument
that it is not is a single sentence: **a guarantee is adjudicable exactly when there is one model
whose vocabulary it is written in.** Thirteen classes, each with a private oracle, means thirteen
vocabularies, which is why S2's boundary claim and S13's canonical claim were argued twice in two
shapes and disagreed once (F2). Nine classes cannot be *combined* to decide a tenth guarantee that
none of them states. One class with four projections can be *read* for any guarantee whose terms
are projections of its judgement.

So the halving is not tidying. It is the construction of the vocabulary in which the second series
can be written at all. Editions 47–51 map guarantees onto that vocabulary one doubling at a time, and
they could not start at edition 43 because in edition 43 there was no single thing to map onto.

## 81.2 The discipline of one fix per edition

Ten editions, ten fixes. The rule that keeps the decade honest is not "one change" — it is that each
edition **states the residue it leaves**, and the next edition's fix must be a direct consequence of
that residue. A residue left twice is a refusal, not a residue: if edition 45 cannot address what
edition 44 left, the decade says so and refuses the merge rather than pretending the seam is closed.

Every edition carries the same six fields, and Appendix S is nothing but those fields in a table:

| Field | What it must contain |
| :--- | :--- |
| **The one fix** | one merge, stated as a subsumption: which classes become which projection of which judgement |
| **Learned from** | the previous edition's residue, named |
| **The measure** | where the edition stands on its series, computed, not asserted |
| **The cost** | what the merge makes harder, stated before it is accepted |
| **The refusal** | one thing the edition was tempted to claim and does not (R28–R37) |
| **The residue** | what the merge does not reach, handed to the next edition |

## 81.3 What an edition may not do to be exponential

An exponential series invites two cheats, and both are refused here in advance.

**Cheat one: halve by deletion.** Merging T4 into T5 by deleting T4's oracle would halve the count
and lose the evidence. Every merge in this decade must show that the merged class *executes the same
cases*, so the case count is conserved even as the class count halves. Appendix S tracks cases, not
just classes, for exactly this reason: 13 classes and 2,713 enumerated cases become 1 class and the
same 2,713 cases.

**Cheat two: double by relabelling.** "S2 is now decided by the judgement model" is a sentence, not
a projection. Each doubling step must state **what the guarantee is a projection of** — a judgement
form, a lattice order, or a rewrite rule — and what remains to be adjudicated for the guarantee to
move a rung. A guarantee mapped to a class it is not a projection of is not mapped; it is renamed.

# Chapter 82. Editions forty-three to forty-six: the gate halves

## 82.1 Edition 43.0 — six merges, thirteen classes to seven

**The one fix.** Every remaining pair of classes that shares a judgement form is merged, and the
mergers are exact: the merged class runs both case sets and reports both verdicts under one oracle.

| Merged | Into | Why they are one judgement |
| :--- | :--- | :--- |
| T4 effects + T5 labels | **the product lattice** | both are four-point lattices over the same form `Γ ⊢ e : τ @ (ε, ℓ)`; effect and label are two components of one point |
| T2 prefix corpus + T7 canonical agreement | **the wire corpus** | both assert properties of one byte string: that it decodes from every prefix, and that it re-encodes identically |
| T3 ownership + T6 reactivity | **the sequence model** | both are component models with a cut-off rule over a graph: a borrow that never widens, a computation that never re-runs |
| T1 leading tokens + T11 kernel | **the judgement model** | T1's leading-token law is decided by the grammar the kernel types; it was always a projection |
| T8 + T9 (specified only) | **the unused pair** | neither is executed; they are merged only so the arithmetic does not carry them as separate debt |
| T10 + T12 (specified only) | **the adjudication pair** | T12's elaboration question is a case of T10's checking question |

T13, the surface census, is the seventh and merges with nothing at 43: it decides no guarantee, and
a governance tripwire is not a model of anything.

**Learned from.** Part XVI's five refusals (R23–R27) all refused a model the book could not execute.
Reading them together, the reason was not the models: it was that each would have needed *another*
vocabulary. Six vocabularies already existed for four judgement forms.

**The measure.** 13 → 7 classes. Cases conserved: 2,713.

**The cost.** A merged class has one failure message for two properties, so a failing merge no longer
says *which* property failed without a second read. The book accepts this: the report must name the
projection that failed, and T4/T5's checker is extended with a `projection:` field.

**The refusal (R28).** *"Thirteen models can be reduced to two: a static model and a dynamic one."*
Tempting, and it would have finished the halving in one edition. Refused: the reduction is not
proven, and an unproven reduction at the root of the decade poisons every edition after it.

**The residue.** Seven classes is one more than four, because T13 merged with nothing. The next
edition has to decide what a governance check *is* in a world of four models.

## 82.2 Edition 44.0 — three merges, seven to four

**The one fix.** The four executed models meet their counterpart in the two specified pairs:

| Merged | Into | Why |
| :--- | :--- | :--- |
| product lattice + wire corpus | **the static model** | effects, labels, framing and canonical form are all decided before the program runs; they are one static judgement with four projections |
| sequence model + judgement model | **the dynamic model** | both decide a step relation: a borrow step and a reduction step are the same shape |
| unused pair + adjudication pair | **the deferred register** | the four specified-only classes are not tests; they are promises, and promises belong in one place |

T13 remains alone again — and that, not the merge, is the edition's real content.

**Learned from.** Edition 43's residue said T13 merges with nothing. The reading that follows is that
T13 is not a class in the same sense as the others: it *checks the vocabulary the other classes are
written in*. It is the type checker of the test suite.

**The measure.** 7 → 4 classes. Cases conserved: 2,713.

**The cost.** The static model now fails in four vocabularies at once; the `projection:` field becomes
mandatory in every verdict, including passes (a pass must say which projections it exercised).

**The refusal (R29).** *"Fold T13 into the deferred register, since it decides nothing."* Refused:
T13 is the only class whose failure would invalidate the *other* classes' vocabulary; putting it
where untested promises go would hide the one check that guards the words.

**The residue.** Four classes, one of which is not a model. The halving has run out of models.

## 82.3 Edition 45.0 — two merges, four to two

**The one fix.** The static and dynamic models become the two halves of one judgement, and T13
becomes a *mode* of it rather than a peer:

| Merged | Into | Why |
| :--- | :--- | :--- |
| static model + dynamic model | **the gate, two modes** | a language has a typing judgement and a step relation; a model of a language has the same two, and they share the term language |
| T13 census + deferred register | **the gate, `census` mode** | the vocabulary check is a check of the term language's surface — the same surface the typing judgement is indexed by |

**Learned from.** Edition 44 left four classes, one of which was not a model. Once T13 is understood
as a *mode* rather than a class, the last merge in the halving is not a merge of models at all: it is
the observation that both modes read the same surface.

**The measure.** 4 → 2 classes. Cases conserved: 2,713.

**The cost.** A single class with modes can no longer be run by a single program without a
dispatcher, and the book now owes an account of what a *verdict* means when the modes disagree
(the static mode says the term is well typed, the census says the attribute it uses is undocumented).
The account is given in 45.4: the modes are ordered, census first, because a vocabulary defect
invalidates a typing verdict and not the reverse.

**The refusal (R30).** *"Call the two modes one class now and let the dispatcher be an implementation
detail."* Refused: a class is what a conformance report can name. Naming one class with two modes
whose disagreement has no written rule would make every future report ambiguous.

**The residue.** Two classes still, and the arithmetic of the second series has not started. The
halving must finish with one class that is *not* two names.

## 82.4 Edition 46.0 — one merge, two to one

**The one fix.** The gate is one class with five projections — type, effect, label, wire, sequence —
and three modes — `census`, `static`, `dynamic`. The two halves of 45 are the same class read twice;
that they were ever two was an artefact of their having been written by different hands in different
decades.

**Learned from.** Edition 45's residue was the word *class*: as long as the report names two, the
disagreement rule of 45.4 is a rule between classes and not between modes. One class, one
disagreement rule.

**The measure.** 2 → 1 class. Cases conserved: 2,713. **The halving is complete: 13 → 7 → 4 → 2 → 1.**

**The cost.** The gate is now a single point of failure for the whole document. The book accepts it
because the alternative was never five points of success: it was five vocabularies, none of which
could adjudicate a guarantee written in another's terms.

**The refusal (R31).** *"Declare the gate complete, since there is now one class to run."* Refused —
and this is the hinge of the whole decade. One class is a *vocabulary*, not a verdict. Nothing has
been executed that was not executed before, and the coverage arithmetic has not moved by one rung.
The decade says so in the same paragraph that reports the merge, because the temptation to confuse
the two is precisely what the next five editions must resist.

**The residue.** A single class and sixteen guarantees that are not yet stated as projections of it.
The second series begins here, and it begins at one.

# Chapter 83. Editions forty-seven to fifty-one: the reach doubles

The second series is not a list of guarantees. It is five doublings, and each doubling is one
guarantee stated as a **projection** of the one class and adjudicated far enough to know what it would
take to move a rung. The order is chosen so that each edition's guarantee is decided by the machinery
the previous edition used: the reach grows along the grain of the gate, not across it.

| Edition | Guarantees mapped | Added | Its projection |
| :--- | ---: | :--- | :--- |
| 47.0 | **1** | S13 canonical identity | `wire` — equal fingerprints iff byte-equal canonical forms is an assertion about the wire projection alone |
| 48.0 | **2** | S2 boundary soundness | `type` — the boundary is the type projection applied at the edge |
| 49.0 | **4** | S4 effect soundness, S5 information-flow soundness | `effect`, `label` — the two components of the product lattice, now separated on purpose |
| 50.0 | **8** | S1 type soundness, S3 ownership soundness, S9 reactive consistency, S11 validator budget | `type`, `sequence`, `sequence`, `census` — the first four that need two projections at once |
| 51.0 | **16** | S6, S7, S8, S10, S12, S14, S15, S16 | the remainder, in one edition, because each turns out to be the same projection read under a different mode |

## 83.1 Why the fifth doubling may take eight at once

Editions 47–50 double honestly and the doubling is labour: one, two, four, eight — each guarantee
needing its own projection argument, its own adjudication debt and its own statement of what a rung
would cost. Edition 51 adds eight in one edition, and that breaks the doubling rule unless it is
explained.

The explanation is the point of the whole decade. Once eight guarantees are stated as projections,
the remaining eight turn out not to need new arguments: S6's protocol safety is the `type` projection
under the fragment mode, S7's placement is the `census` projection read on a security lattice, S12's
evidence recording is the `wire` projection of a signed artifact. They were eight separate claims
*only because* there were eight separate vocabularies to state them in. With one class, they are one
argument applied eight times — and the fifth edition can therefore do the last doubling at once.

That is what "exponential" means here, and it is the one claim in this decade that the book asks to be
read as a claim: the work at edition 51 is smaller than at edition 50, and the reach is twice as large.
If that is false, the decade is only a long tidy-up; §84 states what would falsify it.

## 83.2 What every doubling step owes

Each of the five editions files the same debt, and none of it is paid:

1. **The projection statement** — the guarantee as a sentence about one projection of the gate.
2. **The adjudication requirement** — what must be executed for the guarantee to leave its rung (this
   is §73.1's C1–C4, restated per guarantee).
3. **The boundary** — the cases the projection cannot reach, named, so that the guarantee's qualified
   status survives the merge rather than being lost in it.

S13 is the worked example, filed at 47.0 and unchanged after: the `wire` projection decides the
assertion; adjudication requires K1–K6 executed against the twenty boundary pairs and the
false-incompatible rate measured under load; the boundary is that the projection says nothing about
cross-version comparison, which is why S13 remains **qualified** and does not move to E4 even after
the merge.

# Chapter 84. Edition 52.0: the audit, and the refusal to call mapping coverage

## 84.1 What the decade can and cannot show

At 52.0 the book contains one class, five projections, three modes, sixteen projection statements,
2,713 conserved cases and ten editions of residue. The ledger it does *not* change:

| | At 42.0 | At 52.0 |
| :--- | :--- | :--- |
| Test classes specified | 13 | **1** (subsumed; 2,713 cases conserved) |
| Guarantees at E4 | 0 | **0** |
| Guarantees at E3 | 8 | **8** |
| Guarantees at E2 | 5 | **5** |
| Guarantees at E1 | 3 | **3** |
| Surface (attributes / parameter keys) | 48 / 42 | **48 / 42** |
| Invariants weakened | 0 | **0** |
| Executed by the conformance kit | 9 classes | **the same 9 modules**, unchanged |

The kit is unchanged on purpose. The subsumption is *specified*; the next conformance run would have
to rebuild the harness to witness it, and this document may not pretend a rebuild happened. Profile
`v42-census` therefore still describes the run, and the book says so in the same table rather than in
a footnote.

## 84.2 The refusal that defines the decade (R32)

*"The gate now decides sixteen guarantees; coverage is 16 of 16."*

Refused, categorically, and the refusal is the decade's result rather than its caveat. A projection
statement says **what a guarantee is a sentence about**. It does not say the sentence is true. S13's
projection was available at 42.0 and S13 was qualified at 42.0; nothing in editions 43–51 executed a
canonicaliser, so nothing in them can move S13.

The distinguished version of the same refusal: **mapping is not measuring.** A book that confuses the
two gets a decade of green ledgers and no evidence, which is the failure mode this project has been
refusing since §53.

## 84.3 What would falsify the decade

Stated so that it can be attacked:

1. If two of the five projections turn out to need different term languages, the one class is a
   facade and the halving is bookkeeping (the specific risk: `sequence` over a step relation that is
   not the typing judgement's term language).
2. If any of the sixteen projection statements cannot state its boundary, the guarantee was not a
   projection and edition 51's eight-at-once is unsound.
3. If the rebuilt harness reports a verdict the old nine modules do not, the subsumption changed
   behaviour rather than vocabulary.

None of the three is currently refuted, and none is currently verified. That is the honest position of
a document that specifies without implementing, and it is the position every decade in this book has
occupied.

## 84.4 The residue the next decade inherits

One class, sixteen statements, one unchanged kit, and a debt with a number: to move a single guarantee
from E3 to E4 requires the C1–C4 conditions executed against the projection, which requires a
harness. Edition 53 cannot be another merge. The book's next decade must either build the harness or
refuse the rung — and Chapter 86 says which it thinks is honest.

# Chapter 85. What the decade costs

Every merge halved a number and lengthened a paragraph. The costs, in the order they were accepted:

| Edition | Cost accepted | Paid by |
| :--- | :--- | :--- |
| 43.0 | one failure message for two properties | a mandatory `projection:` field in every verdict |
| 44.0 | passes must also name their projections | a report format change, specified in S.4 |
| 45.0 | modes can disagree, so the modes need an order | census before static before dynamic (45.4) |
| 46.0 | the gate is a single point of failure | accepted: it was never five points of success |
| 47–51 | each guarantee owes a boundary statement | filed per guarantee in Appendix S.5 |
| 52.0 | the decade changes no rung | stated in the ledger, not the footnotes |

Two costs are permanent and worth naming plainly. The gate is now load-bearing in a way it was not:
a defect in the one class is a defect in every guarantee's story. And the report format changed twice
in four editions, which means any tool written against 42.0's format is obsolete — including this
repository's kit, which is why the kit's own output declares the profile it was built for.

# Chapter 86. What edition fifty-three inherits

The decade ends with the gate small and the evidence unchanged. Three things follow, and only one of
them is a design question.

**First, the harness.** A single class with five projections is buildable in a way thirteen classes
were not: one parser, one term language, five readings. The next decade's honest first move is to
build it, and to let the projection verdicts be the first thing it reports — including the ones
expected to fail. That is what makes the sixteen statements testable rather than merely stated.

**Second, the rungs.** Eight guarantees at E3 and eight across E2/E1 will not move until adjudication
is executed. The book does not lower the ladder (R11, and §73.1 stands); it does not raise the claims
(R32); it waits, with the debt numbered.

**Third, the questions.** Ten were open at 42.0. The decade closes one — **Q37**, who may check T12 —
by dissolution: T12 is no longer a class, and its cases are the `dynamic` mode's. It opens ten
(Q45–Q54), of which four remain open at 52.0 and six are closed on arrival in Appendix S.6. The
register at 52.0 is therefore 54 asked, 13 open, and every one of the thirteen is a question about
*evidence*, not about vocabulary — which is the clearest sign the decade did what it intended.

The future this decade tries to leave is not a longer book. It is a book whose machinery is small
enough that the only remaining question is the one it has always refused to fake: **has anyone
actually run it.**
