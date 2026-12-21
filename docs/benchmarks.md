# Benchmarks

Numbers in the README and on the landing page come from the setup below. They compare frameworks, not hardware, so run them on your own machine before drawing conclusions.

Every release is measured again: see [Updating the numbers](#updating-the-numbers).

## Setup

- Machine: 4 vCPU and 8 GB RAM on Linux 6.12 since 0.0.7 (16 GB and Linux 6.18 before). Load generator and server on the same machine.
- Load: [oha](https://github.com/hatoo/oha) 1.17, `oha -z 10s -c 64 --no-tui <url>`, after one warm-up second.
- App: the `default` volt template (shadcn/ui card, input, buttons, lucide icons, Tailwind CSS v4, todo list from a loader, two server actions). The Next.js app is the same UI ported to the current Next.js release with server components, `export const dynamic = "force-dynamic"` on `/` and server actions with `revalidatePath`.
- volt: `volt build`, then the release server binary with default `volt.toml` (one render worker per CPU).
- Next.js: `next build`, then `next start` (a single Node.js 22 process, default settings).
- Memory: resident set size of all server processes, idle after startup and right after the load runs.

## Results (volt.rs 0.0.7, 21 Dec 2026)

Next.js 16.5.3 on Node.js 22.24, oha 1.17, 4 vCPU (AMD EPYC 9554) and 8 GB RAM, both servers in one Docker container with host networking. Two server starts with two runs each, averaged; the volt runs differed by up to 10 % on `/` and 18 % on `/about`. The first Next.js run after a start is about a third slower than the second while V8 warms up, so its `/` average sits between the two. Default `volt.toml`.

| Metric | volt.rs 0.0.7 | Next.js 16.5.3 | Ratio |
| --- | ---: | ---: | ---: |
| `/` dynamic SSR, req/s (`-c 64`) | 1,304 | 328 | 4.0× |
| `/` p50 / p99 latency | 49 ms / 62 ms | 196 ms / 421 ms | |
| `/` req/s and p99 at `-c 256` for 20 s | 1,293 / 242 ms | 396 / 4,337 ms | |
| `/about` static, req/s | 38,275 | 1,962 | 19.5× |
| `/about` p50 / p99 latency | 1.6 ms / 3.5 ms | 31 ms / 50 ms | |
| RSS idle | 20 MB | 95 MB | 4.8× less |
| RSS after 10 s at `-c 64` | 47 MB | 276 MB | 5.9× less |
| Peak RSS over 20 s at `-c 256` | 56 MB | 367 MB | 6.6× less |
| RSS 35 s after the load stops | 30 MB | 154 MB | |
| Start to first response | 51 ms | 494 ms | |
| Production build (Rust already compiled) | 1.2 s | 5.7 s | |
| Deploy size | 12 MB binary + 3.5 MB `.volt` | 29 MB `.next` + 464 MB `node_modules` | |

This machine has 8 GB of RAM instead of 16 GB and a different CPU than the 0.0.6 run, so compare the ratios rather than the absolute numbers across releases.

## Results (volt.rs 0.0.6, 15 Dec 2026)

Next.js 16.5.2 on Node.js 22.23, oha 1.17, 4 vCPU and 16 GB RAM. Two runs per server, averaged; the runs differed by less than 4 %. Default `volt.toml`, so workers keep function source.

| Metric | volt.rs 0.0.6 | Next.js 16.5.2 | Ratio |
| --- | ---: | ---: | ---: |
| `/` dynamic SSR, req/s (`-c 64`) | 1,189 | 331 | 3.6× |
| `/` p50 / p99 latency | 53 ms / 64 ms | 190 ms / 397 ms | |
| `/` req/s and p99 at `-c 256` for 20 s | 1,178 / 255 ms | 397 / 1,992 ms | |
| `/about` static, req/s | 34,755 | 1,877 | 18.5× |
| `/about` p50 / p99 latency | 1.8 ms / 3.9 ms | 32 ms / 53 ms | |
| RSS idle | 19 MB | 84 MB | 4.4× less |
| RSS after 10 s at `-c 64` | 45 MB | 269 MB | 6.0× less |
| Peak RSS over 20 s at `-c 256` | 56 MB | 318 MB | 5.7× less |
| RSS 35 s after the load stops | 30 MB | 131 MB | |
| Start to first response | 59 ms | 612 ms | |
| Production build (Rust already compiled) | 1.3 s | 5.6 s | |
| Deploy size | 12 MB binary + 3.5 MB `.volt` | 29 MB `.next` + 464 MB `node_modules` | |

Dynamic throughput is lower than in 0.0.5 because workers keep function source for `Function.prototype.toString` (see the 0.0.6 changelog); `[server] function_source = false` gives it back for apps that never stringify functions.

## Results (volt.rs 0.0.1)

| Metric | volt.rs | Next.js 16.4.6 | Ratio |
| --- | ---: | ---: | ---: |
| `/` dynamic SSR, req/s | 1,977 | 329 | 6.0× |
| `/` p50 / p99 latency | 32 ms / 42 ms | 186 ms / 450 ms | |
| `/about` static, req/s | 36,352 | 1,711 | 21× |
| `/about` p50 / p99 latency | 1.7 ms / 3.6 ms | 34 ms / 71 ms | |
| RSS idle | 19 MB | 85 MB | 4.5× less |
| RSS after load | 49 MB | 268 MB | 5.5× less |
| Start to first response | 73 ms | 375 ms | |
| Production build | 1.1 s | 5.9 s | |
| Deploy size | 4.1 MB binary + 4.2 MB `.volt` | 33 MB `.next` + 571 MB `node_modules` | |

## Results (0.0.5, memory work)

Measured on a machine of the same spec with the `default` template, after the SSR leak fix, the elastic worker pool and bytecode loading. Release build (fat LTO), load generator on the same machine. Versions 0.0.2 to 0.0.4 leaked about 20 KB per streamed render, so their memory under sustained load grew until renders failed; they are not listed. These numbers are from 0.0.5, which compiled the bundle without function source; since then workers keep it by default for `Function.prototype.toString`, about 2.5 MB more per worker (11 MB with four workers under load), and `[server] function_source = false` gives these numbers back.

| Metric | volt.rs (unreleased) |
| --- | ---: |
| `/` dynamic SSR, req/s (`-c 64`) | 1,725 |
| `/` p50 / p99 latency | 37 ms / 44 ms |
| `/about` static, req/s | 36,658 |
| RSS idle | 16 MB |
| RSS after 10 s at `-c 64` | 39 MB |
| Peak RSS over 20 s at `-c 256` | 51 MB |
| RSS 35 s after the load stops | 29 MB |
| Start to first response | 70 ms |
| Server binary | 11.9 MB |

### Constrained environments

The same binary inside a cgroup that limits memory and CPU (cgroup v1 here; `systemd-run` below does the same on v2). `available_parallelism` follows the CPU quota, so the pool stays at one worker. No request failed and the memory limit was never hit.

| Memory limit | CPU quota | Connections | `/` req/s | `/` p99 | `/about` req/s | Peak memory (cgroup) | Start |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 MB | 1 CPU | 64 | 491 | 151 ms | 16,815 | 17 MB | 90 ms |
| 32 MB | 25 % | 32 | 114 | 380 ms | 3,875 | 13 MB | 225 ms |
| 24 MB | 10 % | 16 | 44 | 496 ms | 1,580 | 13 MB | 501 ms |

## Reproduce

```bash
cargo install oha
npm create volt-rs@latest bench-app -- --template default
cd bench-app && npx volt build
PORT=3100 ./target/release/bench-app &
oha -z 10s -c 64 --no-tui http://localhost:3100/
oha -z 10s -c 64 --no-tui http://localhost:3100/about

# a constrained run: 24 MB of memory, 10 % of one CPU
systemd-run --user --scope -p MemoryMax=24M -p CPUQuota=10% env PORT=3100 ./target/release/bench-app
```

## Updating the numbers

The README tables, this page and the landing page show the same measurements, and they are refreshed on every release:

1. Before tagging `vX.Y.Z`, run the setup above against the release build and the latest stable Next.js, two runs per server.
2. Add a `Results (volt.rs X.Y.Z, <date>)` section at the top of the results here and keep the older sections below it as history.
3. Replace the table in `README.md` and `README.ru.md` and the figures on the landing page with the new numbers, with the versions and the date.
4. When a number gets worse, say why in the new section, as the 0.0.6 section does.

A release whose numbers are not updated is not finished.

## Notes

- A single `next start` process uses one core for rendering; Node.js clustering would raise its throughput, at a proportional memory cost.
- The volt render pool grows from `server.min_workers` (1) to `server.workers` (the CPU count, at most 4) while requests queue up, and shrinks again when idle. Each worker is an isolated QuickJS heap of about 10 MB under load, so memory grows roughly linearly with workers.
- Static pages in volt are served from memory with precomputed headers, which is why they approach raw HTTP server speed.
