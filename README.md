# Sequence Alignment in Rust

### Dynamic Programming implementation of Needleman–Wunsch and Smith–Waterman algorithms

---

## Overview

This project implements two fundamental sequence alignment algorithms **Needleman–Wunsch** and **Smith–Waterman** using dynamic programming in Rust.

Sequence alignment is a core problem in computational biology, used to compare DNA, RNA, or protein sequences(protein sequences not implemented in this project). This implementation focuses on clarity and correctness while staying close to the mathematical formulation of the algorithms.

---

## Features

* Global alignment using Needleman–Wunsch
* Local alignment using Smith–Waterman
* Dynamic programming matrix construction
* Traceback to recover optimal alignments
* Configurable scoring system (match, mismatch, gap penalty)
* Clean and modular Rust library

---

## Algorithms

### Needleman–Wunsch (Global Alignment)

The Needleman–Wunsch algorithm computes the optimal **global alignment** between two sequences. It ensures that the entire length of both sequences is aligned, introducing gaps where necessary.

Key ideas:

* Builds a scoring matrix from top-left to bottom-right
* Considers match, mismatch, and gap penalties
* Uses traceback to reconstruct the optimal alignment
* Used mostly when two sequences are of the similar decendants
* 
---

### Smith–Waterman (Local Alignment)

The Smith–Waterman algorithm computes the optimal **local alignment**, identifying the most similar subsequences within two sequences.

Key ideas:

* Similar to Needleman–Wunsch but resets negative scores to zero
* Finds the highest-scoring local region
* Traceback starts from the maximum value in the matrix
* Used mostly when two sequences are of different decendants
  
---

## How It Works

1. Initialize a scoring matrix
2. Fill the matrix using recurrence relations
3. Track decisions (match, insert, delete)
4. Perform traceback to reconstruct alignment

---

## Scoring System

The alignment is controlled by configurable parameters:

| Parameter        | Description                      |
| ---------------- | -------------------------------- |
| Match Score      | Reward for matching bases        |
| Mismatch Penalty | Penalty for mismatches           |
| Gap Penalty      | Penalty for insertions/deletions |

---

## Example

Input:

```
Sequence 1: GATTACA
Sequence 2: GCATGCU
```

Output (example global alignment):

```
G-ATTACA
GCA-TGCU
```

---

## Project Structure

```
src/
├── global.rs
├── lib.rs
├── local.rs
├── main.rs
├── result.rs
├── scoirng.rs
├── sequence.rs
├── tests.rs
└── traceback.rs
```

---

## How to Run

### Build

```bash
cargo build --release
```

### Test

```bash
cargo test
```

You can modify input sequences and scoring parameters in the source code or extend the CLI for dynamic input.

---

## Implementation Details

* Uses 2D matrices (Vec<Vec<i32>>) for dynamic programming
* Efficient memory access patterns
* Clear separation between scoring logic and alignment logic
* Traceback implemented to reconstruct alignments

---

## Limitations

* Not optimized for very large genome-scale inputs
* Uses basic scoring (no affine gap penalties)
* Single-threaded implementation

---

## Future Improvements

* Add affine gap penalties
* SIMD/vectorized optimization for performance
* Parallel computation for large sequences
* File input support (FASTA format)
* Visualization of alignment matrices

---

## Learning Outcomes

This project helps in understanding:

* Dynamic programming in practice
* Sequence alignment algorithms
* Trade-offs between global and local alignment
* Rust for performance-oriented scientific computing

---

## Notes

This implementation is designed to be readable and educational, making it suitable for learning and experimentation. It can also serve as a foundation for more advanced bioinformatics tools.

---
