# bytefreq-cli

Byte frequency table and Shannon entropy estimate for one binary file. The
reader pulls the file in 64 KiB chunks into a fixed 256-slot counter array, so
memory use stays flat no matter how large the input is. Entropy is reported in
bits per byte, where 8.0 is the ceiling for uniformly distributed data.

## Quick start

```
cargo build --release
./target/release/bytefreq-cli /bin/ls --top 8
```

## Flags

| flag | argument | default | meaning |
| --- | --- | --- | --- |
| `--top` | N | 16 | byte values printed, ordered by descending count |
| `-h`, `--help` | none | none | print usage and exit 0 |

Both `--top N` and `--top=N` are accepted. N must be a positive integer; zero
or a non-numeric value is rejected with exit code 2.

## Sample output

```
$ bytefreq-cli /bin/ls --top 4
file: /bin/ls
bytes: 142144
distinct: 250
entropy: 5.9137 bits/byte

  byte  dec  char   count   share
  0x00    0     .   21388   15.04%
  0x20   32        12044    8.47%
  0x48   72     H    5120    3.60%
  0xff  255     .    4902    3.45%
```

## Exit codes

| code | condition |
| --- | --- |
| 0 | table written to stdout |
| 1 | file missing, unreadable, or zero bytes long |
| 2 | unknown flag, missing path, or invalid `--top` value |

## Method

- H = -sum over counters of p log2 p, with p = count / total
- ties in the top list fall back to ascending byte value, so output is stable
- an empty file is an error rather than a zero-entropy table

## Tests

```
cargo test
```
