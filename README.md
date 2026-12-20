<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rustc-hash-rattle</h1>

<p align="center">
  <strong>Fx, the quick hash function of the Rust compiler, proved equal to a short definition</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-lang/rustc-hash"><code>rustc-hash</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rustc--hash%202.1.5-26%2C930%20cases-blue" alt="tested against rustc-hash 2.1.5: 26,930 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-lang/rustc-hash"><img src="https://img.shields.io/badge/port%20of-rustc--hash-dea584?logo=rust&amp;logoColor=white" alt="port of: rustc-hash" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Fx takes an integer with one addition and one multiplication, and rotates the bits once at the end. The Rust compiler
uses it for its hash maps, since it has to be quick for small keys.

**It isn't made to resist chosen collisions.** Whoever picks the keys can make them all collide, and a seed doesn't
help. For keys that come from strangers, use a hash with a secret key, such as
[siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle).

```rust
use rustc_hash::{FxBuildHasher, FxHashMap, FxLawfulMap};

let mut hasher = FxBuildHasher.build_hasher();
hasher.write_u32(7);
hasher.write(b"lamp");
assert!(hasher.finish() == 0xf61d_b949_c94f_8a4a);

// The crate's map
let mut map: FxHashMap<u32, u32> = FxHashMap::default();
map.insert(22, 44);
assert!(map[&22] == 44);

// A map with the same hashes for integers, of which a contract can say what a lookup gives
let mut stock: FxLawfulMap<u32, u32> = FxLawfulMap::default();
stock.insert(7, 100);
assert!(stock[&7] == 100);
```

| Claim | Basis |
|:--|:--|
| Each hash is the one of a [definition of a page](rustc_hash/specs/Lib.antt), for every seed, every integer, every slice and every order of the calls | **Proved** |
| Two different integers of up to 64 bits never have the same hash, if the seed is the same | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 26,930 cases | **Tested** |
| Compared with the Rust crate it is as fast for 64-bit integers, up to 19 % slower for slices below 32 bytes, 19 % faster for long ones, and 28 % slower for `get` in a map | **Measured**, on one machine |
| The definition is the right one | **Tested** only: no standard has one, so it is the crate's own, taken from its source |
| It is a good hash, or it resists attacks | **No claim** for the first, and it doesn't do the second |

**Related work.** The default hasher of Rattle's own maps,
[`FoldHasher`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/third_party/wyhash/core/src/hash/fold.rt),
is quick and not cryptographic either, multiplies in a similar way, and has contracts that say which number it gives.
Its numbers are others than those of Fx. [Constantine3/rtik](https://github.com/Constantine3/rtik/blob/22e7745bc9cf0604c05521585946d5284fb31fdf/src/marker_order.rt)
has a function in Rattle that computes the same hash of a string for one of its tables, without a contract. This one has
the interface of the Rust crate, and proofs that its hashes are those of the definition.

## Features

- **The numbers of `rustc-hash` 2.1.5** on 64 bits, for integers, slices and strings, with and without a seed.
- **Proved from a short definition**, for slices of every length.
- **`FxHashMap` and `FxHashSet`**, as in the crate, and `FxLawfulMap` and `FxLawfulSet`, whose lookups can be proved.
- **Laws for your own proofs**, and for a fair picture also the collisions that everybody can write down.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/rustc-hash-rattle.git
cd rustc-hash-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/rustc-hash.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/rustc-hash.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take seconds.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rustc_hash_rattle")
local_path_override(module_name = "rustc_hash_rattle", path = "../rustc-hash-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rustc_hash_rattle//rustc_hash",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of the hash on numbers and lists of bytes, [`rustc_hash/specs/Lib.antt`](rustc_hash/specs/Lib.antt).

No standard and no paper defines this hash. So the definition is the crate's own, read from the source of version 2.1.5
and its comments, and **the proof says that the fast code does the same as this short definition**, and no more. These
are its main lines:

```
add word hash = (hash + word) * multiplier % 2 ^ 64

finish hash = hash * 2 ^ 26 % 2 ^ 64 + hash / 2 ^ 38

mix x y = bit_xor (x * y % 2 ^ 64) (x * y / 2 ^ 64)

streams zero _ = (seed1, seed2)
streams (suc n) bytes =
    let before = streams n bytes in
    (before.1, mix (bit_xor before.0 (word 8 (16 * n) bytes)) (bit_xor guard (word 8 (16 * n + 8) bytes)))

hash_bytes bytes =
    let len = length bytes in
    let stream = streams ((len - 1) / 16) bytes in
    let last = ends bytes in
    bit_xor (mix (bit_xor stream.0 last.0) (bit_xor stream.1 last.1)) len

write bytes = add (hash_bytes bytes)
```

The proof checker also computes [fourteen of the hashes](rustc_hash/proofs/Examples.antt) in the crate's own tests from
it.

```mermaid
flowchart LR
    src["<b>rustc_hash/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rustc_hash/specs</b><br/>the short definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rustc_hash/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher as one number, the hash so far.

| Function | Promise |
|:--|:--|
| `FxHasher::default`, `FxHasher::with_seed` | The number is 0, or the seed |
| `write_u8` to `write_u64`, `write_usize` | It becomes `add number` of the one before |
| `write_i8` to `write_i64`, `write_isize` | The same, with the unsigned number that has the same bits |
| `write_u128`, `write_i128` | Two such steps, the low half first |
| `write` | It becomes `add (hash_bytes bytes)` of the one before |
| `finish` | `finish` of the number. The hasher stays as it was |
| `FxBuildHasher::build_hasher`, `FxSeededState::build_hasher` | A hasher with the number 0, or with the seed |
| `FxLawfulHasher` | [`step`](rustc_hash/specs/Lawful.antt): a slice of 1, 2, 4, 8 or 16 bytes is the number that it spells, and all else is as above |

[`rustc_hash/specs/Lemmas.antt`](rustc_hash/specs/Lemmas.antt) has laws for callers. Some say what the hash gives:

- `integers-differ`: two different integers of up to 64 bits never have the same hash, if the seed is the same.
- `seeds-differ`: two seeds never give the same hash for the same writes.
- `step-u8` to `step-u128`: `FxLawfulHasher` gives integers the hash that `FxHasher` gives them.

The others say what it doesn't give:

- `cuts-count`: **it matters how a slice is cut.** The bytes 1 and 2 in one `write` and in two make different hashes.
  The checker computes both. In FNV or SipHash, the cut makes no difference.
- `empty-counts`: an empty slice always changes the hash.
- `bytes-count`: **a number isn't the same as its bytes.** `write_u32(1)` and `write` of its four bytes make different
  hashes.
- `zeros`: with a seed of 0, zeros at the start leave no trace. A hasher that got `write_u32(0)` is still a new one.
- `pairs-collide`: for any two numbers `a` and `b`, writing `a` and then `b + multiplier` gives the same as `a + 1` and
  then `b`, with every seed.
- `slices-collide`: all slices of 16 bytes that start with the 8 bytes of `SEED1` become the same word, whatever the
  other 8 are.

### Maps, and what is proved about them

Rattle's contracts for maps say what a lookup gives only if the hasher gives a key the same number each time, and they
can say that only of a hasher that takes a number as it takes the number's bytes. Fx doesn't, as `bytes-count` shows.
So there are two kinds of maps here:

| | Hashes | What a contract says of a lookup |
|:--|:--|:--|
| `FxHashMap`, `FxHashSet` and the ones with a seed | Those of the crate | Nothing. They are memory safe, and [tested](#tests) |
| `FxLawfulMap`, `FxLawfulSet`, which the crate doesn't have | The same for integers, others for some slices | All that the standard library proves about its maps |

The same holds for the trait `std::hash::Hasher`: its contracts promise nothing about `FxHasher`. The methods that you
call on an `FxHasher` directly are its own, with the contracts of the table above. In the trait's methods, `prove!`
states the same results, so the build checks them, but a caller can't build on that.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Here the definition comes from the same source as the code, so a slip in reading it could be in both. The
  known hashes and the test against the crate are there to find that.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, or how often the keys of a real program collide. A program can still
end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 399 | 118 | 567 |

Most of the proofs are on slices: that a loop over two blocks at a time gives what the definition says one block at a
time, for every length, and that a number's bytes spell the number.

## Design

Each integer is one step. A slice first becomes one word, in two streams that don't wait for each other:

```mermaid
flowchart LR
    int["an integer"] --> word["<b>a word</b><br/>64 bits"]
    slice["a slice"] --> even["blocks 0, 2, 4, …<br/>multiply, xor"]
    slice --> odd["blocks 1, 3, 5, …<br/>multiply, xor"]
    slice --> last["the last 16 bytes<br/>and the length"]
    even --> join["<b>multiply_mix</b>"]
    odd --> join
    last --> join
    join --> word
    word --> step["<b>add, then multiply</b>"]
    state["hash so far"] --> step
    step --> state
    state --> fin["<b>finish</b><br/>rotate by 26"]
    fin --> out["hash<br/>64 bits"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class join,step,fin step
    class out done
```

The Rust crate takes one block of 16 bytes in each turn of its loop and then swaps the streams. Here a turn takes two
blocks, one for each stream, so there is nothing to swap. The last 16 bytes may overlap the last block, and a slice
below 16 bytes is read as two words that may overlap each other. So no length needs a loop over single bytes.

The last multiplication has its best bits at the top, and a map looks at the lowest ones. `finish` rotates them down.

## API

| Part | Available |
|:--|:--|
| `FxHasher` | `default`, `with_seed`, `write`, `write_u8` to `write_u128`, `write_usize`, `write_i8` to `write_i128`, `write_isize`, `finish`, `Default`, `Clone`, `std::hash::Hasher` |
| `FxBuildHasher` | `build_hasher`, `BuildHasher`, `Default`, `Clone`, `Copy` |
| `FxSeededState` | `with_seed`, `build_hasher`, `BuildHasher`, `Clone` |
| Maps and sets | `FxHashMap`, `FxHashSet`, `FxHashMapSeed`, `FxHashSetSeed` |
| Not in the Rust crate | `FxLawfulHasher`, `FxLawfulBuildHasher`, `FxLawfulMap`, `FxLawfulSet` |

Neither the crate nor this library has `FxHasher::new`. Use `FxHasher::default()`.

### What is missing

- `FxRandomState`, `FxHashMapRand` and `FxHashSetRand`, the feature `rand`. They need random numbers.
- The hash for targets with 32 bits, and the one for targets without a wide multiplication. They give other numbers.
- `write_length_prefix` and `write_str`, which the crate has only with the feature `nightly`.
- A `no_std` build.
- A proof of what a lookup in `FxHashMap` gives, for the reason [above](#maps-and-what-is-proved-about-them).

### What differs

- Rattle's standard library writes a slice of integers such as `[u32]` number by number, and Rust's writes all its bytes
  at once. So `hash_one(&[1u32, 2][..])` gives another number here than in Rust. Integers, `bool`, `char`, strings,
  `[u8]` and tuples of these agree, and the tests cover them. `write` itself gives the same in both.
- The methods of `FxHasher` can be called without the trait `Hasher` in scope.

## Use it with an AI model

[`skills/rustc-hash-rattle`](skills/rustc-hash-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rustc-hash-rattle
/plugin install rustc-hash-rattle@rustc-hash-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rustc-hash-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Count how often each number occurs in a slice with an FxLawfulMap, and prove that the counts are right.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`rustc_hash/src`](rustc_hash/src) | The code, with its contracts |
| [`rustc_hash/specs`](rustc_hash/specs) | The definition of the hash, and laws for callers |
| [`rustc_hash/proofs`](rustc_hash/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes the hashes of 26,930 cases, and compares each with that of the Rust crate 2.1.5. A case has
a seed, some bytes, and four numbers. A quarter of the cases write one slice, a quarter write pieces, a quarter write
pieces with an integer of each type after each, and most of the rest hash keys of several types with `hash_one`. In 790
cases, maps and sets with and without a seed take keys and give them back. The lengths are all from 0 to 1,100, some
around 64 KiB and 1 MiB, 3,000,001 and 200 random ones. The bytes are random, all 0, all 255, all high or counting up,
and the seeds are 0, 1, the largest and random ones. For `FxLawfulHasher`, the Rust side applies its rule to the crate's
`FxHasher`. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the multiplier has a wrong digit
- the hash is multiplied first, and then the word is added
- `with_seed` keeps only the low half of the seed
- a new hasher starts from 1
- `write_u8` writes the byte twice
- `write_u128` takes the high half first
- `write_i8` extends the sign to 64 bits
- `write_usize` drops the high half
- `finish` rotates by 20, as version 2.1.0 of the crate did
- the trait's `finish` doesn't rotate
- the trait's `write_u32` writes a second number
- `SEED2` has a wrong digit
- the second word of a block isn't guarded against zeros
- only the low half of the product is used
- 8 bytes are read as 4 and 4
- the middle byte is the one before the middle
- 17 bytes that are left get no block
- the last 32 bytes count as two blocks
- both streams take the first block
- the streams don't change places after a single block
- the last two words are swapped
- the length is left out
- `FxBuildHasher` makes hashers with a seed
- `FxSeededState` forgets its seed in maps
- `FxLawfulHasher` reads two bytes the wrong way round
- `FxLawfulHasher` takes 4 bytes as any other slice
- `write_u16` of `FxLawfulHasher` drops the high byte

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `rustc-hash` 2.1.5, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the
last column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `write_u32` and `finish` | 0.39 ns | 0.44 ns | **0.25 ns** |
| `write_u64` and `finish` | 0.37 ns | 0.37 ns | **0.35 ns** |
| `write_u128` and `finish` | 0.72 ns | 0.44 ns | **0.35 ns** |
| `write_u64`, one after the other, each | 1.18 ns | 1.18 ns | 1.18 ns |
| 3 bytes | 3.68 ns | **3.37 ns** | **3.37 ns** |
| 6 bytes | 3.09 ns | **2.77 ns** | **2.77 ns** |
| 15 bytes | **2.68 ns** | 2.76 ns | 2.76 ns |
| 24 bytes | 3.67 ns | **3.08 ns** | **3.08 ns** |
| 64 bytes | **4.58 ns** | 4.87 ns | 4.87 ns |
| 1 to 32 bytes, in no order | 3.01 ns | 2.86 ns | **2.63 ns** |
| 1 KiB | **51.3 ns** | 58.4 ns | 58.0 ns |
| 64 KiB | **3,379 ns** | 4,011 ns | 4,012 ns |
| `FxHashMap`, 10,000 inserts, each | **13.3 ns** | 17.4 ns | 17.2 ns |
| `FxHashMap`, `get` | 3.67 ns | 2.87 ns | **2.83 ns** |
| `FxLawfulMap`, 10,000 inserts, each | 12.5 ns |  |  |
| `FxLawfulMap`, `get` | 3.74 ns |  |  |
| `HashMap` with its default hasher, 10,000 inserts, each | **14.2 ns** | 34.8 ns | 35.4 ns |
| `HashMap` with its default hasher, `get` | **4.22 ns** | 11.81 ns | 11.60 ns |

The first three rows hash 1,024 integers, each with a hasher of its own, and the processor works on several at once.

Long slices take 19 GB/s here and 16 GB/s in Rust. This one is slower for most slices below 32 bytes, by up to 19 %, or
a cycle or two of the processor. For 128-bit integers it is slower by 64 %, since rustc uses vectors there. It does that
for `u32` too if it may use AVX2.

The rows on maps compare the maps of the two standard libraries, and not only the hashes: Rattle's inserts quicker, and
Rust's finds quicker. The keys are 10,000 integers of 64 bits. The default hasher in Rust is SipHash-1-3 with a random
key, which protects against chosen keys. Rattle's is a quick one that doesn't, so the last two rows aren't a fair
comparison of the languages. They show what a map gains if it leaves the default for Fx: much in Rust, and little here.

These are the best of 252 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should my map use it?

Only if nobody picks the keys against you. Rattle's default hasher isn't made against that either, and it has lookups
with proofs too, so it is the first choice for a map that has no special needs. Use Fx when you want the numbers or the
interface of the Rust crate. For keys from strangers, use
[siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle) with a random key.

### Does a seed protect a map?

No. `pairs-collide` and `slices-collide` hold for every seed, so the same keys collide in every map. A seed only gives
maps different orders.

### `FxHashMap` or `FxLawfulMap`?

`FxHashMap` if you port a program and want the crate's hashes. `FxLawfulMap` if a contract of yours says what is in the
map. With integers as keys, both do the same.

### May I store the hashes, or send them to another program?

Better not. The crate changed its hash in versions 2.0.0 and 2.1.1, and may do so again. This library
follows 2.1.5.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `rustc-hash` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rustc_hash:rustc_hash.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. Colliding keys are no bug, since the hash isn't made to resist them. If you think that you
have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rustc-hash-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

rustc-hash-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The hash is by Orson Peters. The interface and the definition follow
[`rustc-hash`](https://github.com/rust-lang/rustc-hash), by The Rust Project Developers, which is under the MIT or
Apache-2.0 license, as you choose. None of them has a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what
comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
