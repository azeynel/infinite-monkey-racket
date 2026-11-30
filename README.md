# The Infinite Monkey Experiment: Hamlet and Random Text

## Overview

This project explores the Infinite Monkey Theorem through a computational experiment written in Racket.

The program generates random text using 27 equally likely symbols:

- The 26 letters of the English alphabet (`a`–`z`)
- The space character

It splits the generated character stream into words and compares those words with a dictionary of 4,606 unique words extracted from Shakespeare's *Hamlet*.

The program records:

- The total number of generated words
- The number of unique Hamlet words found
- The total number of matches, including repetitions
- The distribution of matches by word length
- Consecutive runs of two or more matching words
- The longest run found

**Important:** This experiment does not generate or search for the complete text of *Hamlet*. It examines individual word matches and consecutive runs in randomly generated text.

## Source Code

The main program is:

`hamlet-runs-6.rkt`

The Hamlet dictionary is:

`hamlet-words.txt`

Both files must be in the same directory.

The source code is available on GitHub:

https://github.com/azeynel/infinite-monkey-racket

### Additional Example

`random-text-example.rkt` is a simple introductory program that generates a random text of 10,000 characters using the same 27-symbol alphabet.

It splits the generated text into words, displays the words and their lengths, and counts how many words contain five or fewer letters.

This program is intended as a small demonstration of random text generation, not as an efficient implementation for large-scale experiments.

## Latest Experiment

The latest experiment generated:

**10,000,000,000 random characters**

### General results

| Measurement | Result |
|---|---:|
| Generated characters | 10,000,000,000 |
| Total words | 356,686,017 |
| Unique words in Hamlet dictionary | 4,606 |
| Unique matched words | 1,470 |
| Total word matches (including repetitions) | 1,932,834 |
| Two-word runs | 10,350 |
| Three-word runs | 64 |
| Runs of four or more words | 0 |
| Longest run | `as se i` |

### Matches by word length

| Word length | Unique matched words | Total matches |
|---:|---:|---:|
| 1 letter | 2 | 1,016,721 |
| 2 letters | 40 | 752,937 |
| 3 letters | 209 | 145,445 |
| 4 letters | 650 | 16,841 |
| 5 letters | 540 | 861 |
| 6 letters | 28 | 28 |
| 7 letters | 1 | 1 |

### Longest run

The longest consecutive sequence of matching words in this experiment was:

`as se i`

It contained three consecutive words, each of which appears in the Hamlet dictionary.

A run does not necessarily correspond to a phrase or sentence from Shakespeare's play. It simply means that consecutive generated words were all found in the dictionary.

## Hardware and Runtime

The experiment was run on a MacBook Pro with an Apple M1 Pro processor and 16 GB of RAM.

Software environment:

- Racket 9.3 [cs]
- DrRacket
- Memory limit: 256 MB

### Measured execution time

| Measurement | Time |
|---|---:|
| CPU time | 1,710,433 ms |
| Real time | 1,764,708 ms |
| Garbage collection time | 23,061 ms |

The real execution time was approximately **29 minutes and 25 seconds**.

### Estimated time for larger experiments

Assuming the same processing rate, the estimated execution times are:

| Number of generated characters | Estimated time |
|---:|---:|
| 10 billion | 29.4 minutes |
| 100 billion | 4.9 hours |
| 1 trillion | 2.04 days |

These are linear extrapolations based on a single measured run, not actual benchmark results.

The current implementation processes the generated characters sequentially.

## Running the Program

Make sure that `hamlet-runs-6.rkt` and `hamlet-words.txt` are in the same directory.

Run the program with:

```bash
racket hamlet-runs-6.rkt
```

The number of characters to generate can be changed by modifying the value of `k` in the source code:

```racket
(define k 10000000000)
```

## Computing Resources and Optimization

I am an independent researcher based in Turkey, not affiliated with a university.

I would like to run this experiment for 1 trillion characters and possibly at a larger scale.

I am interested in finding:

- Affordable or free computing resources where I could run this program.
- Cloud or academic computing services that may be available to independent researchers.
- Ways to optimize or parallelize the Racket code to make the computation significantly faster.

Suggestions from people experienced with Racket, performance optimization, parallel computing, or high-performance computing would be very welcome.

## A Note on Randomness

The program uses Racket's built-in `random` function to select characters. The experiment therefore relies on a pseudorandom number generator (PRNG), rather than a physical source of true randomness.

The idealized probability model assumes that each of the 27 symbols is selected independently and with equal probability. The behavior and limitations of an actual pseudorandom generator are separate technical considerations.

## License

No license has been specified yet.
