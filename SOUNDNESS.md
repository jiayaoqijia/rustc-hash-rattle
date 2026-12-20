# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`FxHasher` gives the hash that the definition in [`rustc_hash/specs/Lib.antt`](rustc_hash/specs/Lib.antt) gives.**
This holds for every seed, every integer, every slice, and every order of the calls. The contracts are in
[`rustc_hash/src/hasher.rt`](rustc_hash/src/hasher.rt). The definition is the Rust crate's own, taken from its source,
since no standard has one. So the proof says that the fast code does the same as a short definition. It doesn't say that
the definition is a good hash.

**A map or a set with `FxLawfulHasher` is a map or a set.** Rattle's standard library proves that, for each kind of
hasher that gives a key the same number every time. [`rustc_hash/specs/Lemmas.antt`](rustc_hash/specs/Lemmas.antt)
proves that this one does.

**Some laws of the hash**, in the same file. Two different integers of up to 64 bits never have the same hash if the
seed is the same. Two different seeds never give the same hash for the same writes. Pairs of integers and slices that
collide are easy to write down, and they collide with every seed.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| What does `FxHashMap` give for a key? | [Tests](README.md#tests). The contracts of Rattle's maps say it only for hashers that take a number as they take its bytes, and Fx doesn't. `FxLawfulMap` has the proof |
| What does `FxHasher` do in code that takes any `Hasher`? | The trait's contracts promise such code nothing. Inside the methods, `prove!` states the right result, so the build checks them, but a caller can't use it |
| Do few keys collide in practice? | Nothing is proved. The crate's authors chose the constants and measured |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 26,930 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the hash.** It is about a page. If it copied the crate's source wrongly, the code would do the
  same wrong thing, and the proofs would hold. Against that, the proof checker computes fourteen of the hashes in the
  crate's own tests from it, in [`rustc_hash/proofs/Examples.antt`](rustc_hash/proofs/Examples.antt), and the vector
  test compares the code with the crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
