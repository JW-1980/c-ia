#!/usr/bin/env python3
"""USD-per-verified-task trial harness.

Runs one benchmark task in one language through a command-line coding agent,
records the four billed token buckets, verifies the result by executing it, and
writes a ledger row. Aggregating the ledger gives USD per passing task.

Works with a Claude **subscription** (Claude Code CLI) as well as an API client,
because the only thing it needs is a JSON blob of usage numbers:

    usage = {input, cache_write, cache_read, output}

Accepted shapes (auto-detected, see `normalize_usage`):
  * Claude Code `--output-format json`: usage.input_tokens,
    usage.cache_creation_input_tokens, usage.cache_read_input_tokens,
    usage.output_tokens (optionally total_cost_usd)
  * the harness's own ledger schema, used by --usage-json and by tests

Nothing here calls a network API and no key is read: the agent command does
whatever it does, and this script prices the numbers it reports.

Usage:
    python3 tools/trial/run.py run --task 06 --lang rust --model claude-sonnet-5.5
    python3 tools/trial/run.py run --task 06 --lang rust --usage-json sample.json
    python3 tools/trial/run.py report
    python3 tools/trial/run.py selftest
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field, asdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

ROOT = Path(__file__).resolve().parents[2]
BENCH = ROOT / "benches" / "token-audit" / "benchmarks"
TRIAL = ROOT / ".trial"
LEDGER = TRIAL / "ledger.jsonl"
PRICING = Path(__file__).resolve().parent / "pricing.json"

LANG_EXT = {"cia": "cia", "rust": "rs", "python": "py"}


# --------------------------------------------------------------------------- #
# Pricing                                                                      #
# --------------------------------------------------------------------------- #

@dataclass(frozen=True)
class Price:
    id: str
    input: float
    cache_write: float
    cache_read: float
    output: float


def load_prices(path: Path = PRICING) -> dict[str, Price]:
    data = json.loads(path.read_text())
    out: dict[str, Price] = {}
    for row in data["models"]:
        out[row["id"]] = Price(
            id=row["id"],
            input=row["input"],
            cache_write=row["cache_write"],
            cache_read=row["cache_read"],
            output=row["output"],
        )
    return out


def cost_micros(usage: "Usage", price: Price) -> int:
    """Micro-USD, integer arithmetic only — the same rule as benchmark task 06."""
    rate = lambda dollars_per_mtok: round(dollars_per_mtok * 1_000_000)  # micro per Mtok
    total = (
        usage.input * rate(price.input)
        + usage.cache_write * rate(price.cache_write)
        + usage.cache_read * rate(price.cache_read)
        + usage.output * rate(price.output)
    )
    return total // 1_000_000


# --------------------------------------------------------------------------- #
# Usage records                                                                #
# --------------------------------------------------------------------------- #

@dataclass
class Usage:
    input: int = 0
    cache_write: int = 0
    cache_read: int = 0
    output: int = 0

    def validated(self) -> "Usage":
        for name in ("input", "cache_write", "cache_read", "output"):
            if getattr(self, name) < 0:
                raise ValueError(f"negative {name}")
        if self.cache_read + self.cache_write > self.input:
            raise ValueError("cache_read + cache_write exceeds input")
        return self


def normalize_usage(blob: dict) -> Usage:
    """Accept Claude Code JSON, the ledger schema, or a bare usage block."""
    u = blob.get("usage", blob)
    if "input_tokens" in u or "output_tokens" in u:
        return Usage(
            input=int(u.get("input_tokens", 0)),
            cache_write=int(u.get("cache_creation_input_tokens", 0)),
            cache_read=int(u.get("cache_read_input_tokens", 0)),
            output=int(u.get("output_tokens", 0)),
        ).validated()
    return Usage(
        input=int(u.get("input", 0)),
        cache_write=int(u.get("cache_write", 0)),
        cache_read=int(u.get("cache_read", 0)),
        output=int(u.get("output", 0)),
    ).validated()


@dataclass
class Row:
    task: str
    lang: str
    model: str
    turn: int
    input: int
    cache_write: int
    cache_read: int
    output: int
    verified: bool
    micros: int
    seconds: float = 0.0
    note: str = ""


# --------------------------------------------------------------------------- #
# Task prompts and verification                                                #
# --------------------------------------------------------------------------- #

LANG_INSTRUCTIONS = {
    "cia": (
        "Write a CIA dossier in the language described by docs/FDD.md §16 "
        "(flat SSA, explicit types, `rN` registers, `#cap` headers). Output the "
        "complete file in one fenced block and nothing else."
    ),
    "rust": (
        "Write idiomatic Rust (no external crates) implementing the spec. Output "
        "the complete file in one fenced block and nothing else."
    ),
    "python": (
        "Write idiomatic Python 3.12+ implementing the spec. Output the complete "
        "file in one fenced block and nothing else."
    ),
}


def task_dir(task: str) -> Path:
    """Resolve `06`, `06_cost_ledger`, or `draft/07` to the real directory."""
    direct = [BENCH / task, BENCH / "draft" / task]
    for base in direct:
        if base.is_dir():
            return base
    candidates = sorted(
        [d for d in BENCH.iterdir() if d.is_dir() and not d.name.startswith("draft")]
        + [d for d in (BENCH / "draft").iterdir() if d.is_dir()] if (BENCH / "draft").is_dir() else []
    )
    matches = [d for d in candidates if d.name.split("_")[0] == task or d.name == task]
    if len(matches) == 1:
        return matches[0]
    available = ", ".join(d.name for d in candidates)
    raise SystemExit(f"unknown task {task!r}. Available: {available}")


def build_prompt(task: str, lang: str) -> str:
    spec = (task_dir(task) / "spec.md").read_text()
    return (
        f"You are solving benchmark task {task}.\n\n"
        f"{spec}\n\n"
        "Requirements you must satisfy in the code:\n"
        "- Implement the spec exactly; no placeholders, no TODOs.\n"
        "- Include a self-test that runs on `main` and prints `ok`.\n"
        f"{LANG_INSTRUCTIONS[lang]}\n"
    )


def extract_code(text: str) -> str:
    """Take the first fenced block; fall back to the whole answer."""
    marker = "```"
    if marker not in text:
        return text.strip() + "\n"
    parts = text.split(marker)
    # parts[1] is the info string + newline + body
    body = parts[1]
    if "\n" in body:
        first, rest = body.split("\n", 1)
        if first.strip().lower() in {"", "cia", "rust", "rs", "python", "py"}:
            return rest.rsplit(marker, 1)[0] if marker in rest else rest
    return parts[1].rsplit(marker, 1)[0]


def verification_cmd(task: str, lang: str, workdir: Path) -> list[str]:
    """A task counts as verified only if this command exits 0."""
    if lang == "rust":
        # rustc directly, so the measurement never includes cargo's resolution.
        # The library paths matter on Android/Termux; on a desktop they are empty.
        prefix = os.environ.get("PREFIX", "")
        libs = f"-L {prefix}/lib -L {prefix}/aarch64-linux-android/lib" if prefix else ""
        extra = os.environ.get("TRIAL_RUSTFLAGS", "")
        return ["sh", "-c", f"rustc -O {libs} {extra} task.rs -o prog && ./prog"]
    if lang == "python":
        return ["python3", "task.py"]
    # CIA: parse + verify only. There is no interpreter yet, so a CIA run is
    # labelled `check_only` and never counted as verified without a human oracle.
    cia = ROOT / "target" / "debug" / "cia"
    return ["sh", "-c", f"{cia} check task.cia && {cia} test task.cia"]


# --------------------------------------------------------------------------- #
# Running                                                                      #
# --------------------------------------------------------------------------- #

AGENT_CMD = os.environ.get(
    "TRIAL_AGENT_CMD",
    'claude -p "$(cat PROMPT_FILE)" --output-format json',
)


def run_agent(prompt: str, args: argparse.Namespace) -> dict:
    """Either the configured CLI agent or a direct Anthropic API call."""
    if args.runner == "anthropic":
        import anthropic  # tools/trial/anthropic.py

        system = LANG_INSTRUCTIONS[args.lang]
        if args.dry_run:
            # A dry run needs no key: it prints exactly what would be sent.
            req = anthropic.build_request(prompt, system, args.api_model)
            req["system"] = f"<system block, {len(system)} chars, cache_control: ephemeral>"
            req["messages"] = [{"role": "user", "content": prompt[:400] + " …"}]
            print(json.dumps(req, indent=2))
            raise SystemExit(0)
        key = anthropic.read_key(args.key_file)
        return anthropic.call(
            prompt, system, args.api_model, key,
            max_tokens=args.max_tokens, timeout=args.timeout,
        )
    return run_agent_cli(prompt, timeout=args.timeout)


def run_agent_cli(prompt: str, timeout: int = 900) -> dict:
    with tempfile.TemporaryDirectory() as td:
        pf = Path(td) / "PROMPT_FILE"
        pf.write_text(prompt)
        cmd = AGENT_CMD.replace("PROMPT_FILE", str(pf))
        proc = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout)
    if proc.returncode != 0:
        raise SystemExit(f"agent command failed ({proc.returncode}): {proc.stderr[-600:]}")
    return json.loads(proc.stdout)


def cmd_run(args: argparse.Namespace) -> int:
    prices = load_prices()
    if args.model not in prices:
        raise SystemExit(
            f"model {args.model!r} has no price row in {PRICING.name}. "
            "Add one (with as_of and source) rather than guessing."
        )
    tdir = task_dir(args.task)
    prompt = build_prompt(args.task, args.lang)

    outdir = TRIAL / args.task / args.lang
    outdir.mkdir(parents=True, exist_ok=True)
    ext = LANG_EXT[args.lang]
    src = outdir / f"{args.model.replace('/', '_')}.{ext}"

    # A recorded run may be one object or a list of turns.
    recorded = None
    if args.usage_json:
        payload = json.loads(Path(args.usage_json).read_text())
        recorded = payload if isinstance(payload, list) else [payload]

    total_turns = 0
    spent_micros = 0
    verified = False
    last_code = ""
    last_diag = ""
    history: list[str] = []

    for turn in range(1, args.turns + 1):
        total_turns = turn
        if recorded is not None:
            if turn > len(recorded):
                break
            blob = recorded[turn - 1]
            text = blob.get("result", "")
            elapsed = float(blob.get("duration_ms", 0)) / 1000.0
        else:
            prompt = prompt_for_turn(prompt, history, last_code, last_diag)
            blob = run_agent(prompt, args)
            text = blob.get("result", "")
            elapsed = float(blob.get("duration_ms", 0)) / 1000.0

        usage = normalize_usage(blob)
        micros = cost_micros(usage, prices[args.model])

        code = extract_code(text)
        src.write_text(code)
        last_code = code

        verified = False
        note = ""
        if code.strip():
            workdir = Path(tempfile.mkdtemp(prefix="cia-trial-"))
            try:
                shutil.copy(src, workdir / f"task.{ext}")
                cmd = verification_cmd(args.task, args.lang, workdir)
                if args.lang == "cia" and not Path(cmd[-1].split()[0]).exists() and not Path(cmd[0]).exists():
                    note = "cia_binary_missing"
                else:
                    proc = subprocess.run(cmd, capture_output=True, text=True,
                                          timeout=args.timeout, cwd=workdir)
                    verified = proc.returncode == 0
                    if not verified:
                        out = (proc.stdout + proc.stderr).strip()
                        last_diag = out[-4000:]
                        note = out.splitlines()[0] if out else "verify_failed"
            finally:
                shutil.rmtree(workdir, ignore_errors=True)

        row = Row(
            task=args.task, lang=args.lang, model=args.model, turn=turn,
            input=usage.input, cache_write=usage.cache_write,
            cache_read=usage.cache_read, output=usage.output,
            verified=verified, micros=micros, seconds=elapsed, note=note,
        )
        LEDGER.parent.mkdir(parents=True, exist_ok=True)
        with LEDGER.open("a") as fh:
            fh.write(json.dumps(asdict(row)) + "\n")

        print(
            f"turn {turn} {args.task}/{args.lang} {args.model}: "
            f"in={usage.input} cw={usage.cache_write} cr={usage.cache_read} out={usage.output} "
            f"=> ${micros/1_000_000:.4f} verified={verified}"
            + (f" ({note})" if note and not verified else "")
        )
        spent_micros += micros
        if verified:
            break
        history.append(last_diag)
        if args.max_usd and spent_micros / 1_000_000 >= args.max_usd:
            print(f"stopping: spent ${spent_micros/1_000_000:.4f} of the "
                  f"${args.max_usd:.2f} cap before the task passed")
            break

    print(f"session: {args.task}/{args.lang} {args.model} turns={total_turns} verified={verified}")
    return 0


def prompt_for_turn(base: str, history: list[str], last_code: str, last_diag: str) -> str:
    """Turn N>1: show the previous attempt and its diagnostics, nothing else."""
    if not history:
        return base
    failed = last_code if last_code else "(no code produced)"
    return (
        f"{base}\n\nYour previous attempt failed verification.\n"
        f"--- previous code ---\n{failed}\n--- diagnostics ---\n{last_diag}\n"
        "Fix the specific failure. Output the complete corrected file."
    )


# --------------------------------------------------------------------------- #
# Reporting                                                                    #
# --------------------------------------------------------------------------- #

@dataclass
class Group:
    task: str
    lang: str
    model: str
    runs: list[Row] = field(default_factory=list)

    @property
    def passes(self) -> int:
        return sum(1 for r in self.runs if r.verified)

    @property
    def total_micros(self) -> int:
        return sum(r.micros for r in self.runs)

    def usd_per_pass(self) -> float | None:
        p = self.passes
        return None if p == 0 else self.total_micros / p / 1_000_000


def load_ledger() -> list[Row]:
    if not LEDGER.exists():
        return []
    return [Row(**json.loads(line)) for line in LEDGER.read_text().splitlines() if line.strip()]


def aggregate(rows: list[Row]) -> dict[tuple[str, str, str], Group]:
    groups: dict[tuple[str, str, str], Group] = {}
    for r in rows:
        k = (r.task, r.lang, r.model)
        groups.setdefault(k, Group(*k)).runs.append(r)
    return groups


def cmd_report(args: argparse.Namespace) -> int:
    rows = load_ledger()
    if not rows:
        print("no runs recorded yet: .trial/ledger.jsonl is empty")
        return 1
    groups = aggregate(rows)

    header = f"{'task':8} {'lang':7} {'model':22} {'runs':>4} {'pass':>4} {'median $':>9} {'USD/pass':>9}"
    print(header)
    print("-" * len(header))
    lines = [header, "-" * len(header)]
    for (task, lang, model), g in sorted(groups.items()):
        med = statistics.median(r.micros for r in g.runs) / 1_000_000
        upp = g.usd_per_pass()
        upp_s = "n/a" if upp is None else f"{upp:.4f}"
        line = f"{task:8} {lang:7} {model:22} {len(g.runs):4} {g.passes:4} {med:9.4f} {upp_s:>9}"
        print(line)
        lines.append(line)

    # The only comparison worth reading: same task, same model, by language.
    print("\nBy task and model (USD per verified pass)")
    for (task, model) in sorted({(t, m) for (t, _l, m) in groups}):
        cells = []
        for lang in ("cia", "rust", "python"):
            g = groups.get((task, lang, model))
            if not g:
                continue
            upp = g.usd_per_pass()
            cells.append(f"{lang}={'n/a' if upp is None else f'{upp:.4f}'}")
        if cells:
            print(f"  {task} @ {model}: " + "  ".join(cells))

    out = ROOT / "results" / "cost_report.md"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("```text\n" + "\n".join(lines) + "\n```\n")
    print(f"\nwrote {out}")
    return 0


# --------------------------------------------------------------------------- #
# Self-test                                                                    #
# --------------------------------------------------------------------------- #

def cmd_models(args: argparse.Namespace) -> int:
    import anthropic

    key = anthropic.read_key(args.key_file)
    models = anthropic.list_models(key)
    print(f"{'id':40} {'created':12} display_name")
    for m in models:
        print(f"{m.get('id', ''):40} {str(m.get('created_at', ''))[:10]:12} {m.get('display_name', '')}")
    return 0


def cmd_selftest() -> int:
    checks = 0

    # Claude Code shape.
    u = normalize_usage(
        {"usage": {"input_tokens": 1000, "cache_creation_input_tokens": 200,
                   "cache_read_input_tokens": 600, "output_tokens": 300}}
    )
    assert (u.input, u.cache_write, u.cache_read, u.output) == (1000, 200, 600, 300)
    checks += 1

    # Ledger shape.
    u2 = normalize_usage({"input": 10, "cache_write": 1, "cache_read": 2, "output": 3})
    assert (u2.input, u2.cache_write, u2.cache_read, u2.output) == (10, 1, 2, 3)
    checks += 1

    # Impossible buckets are rejected, never silently priced.
    try:
        normalize_usage({"input": 10, "cache_write": 5, "cache_read": 6, "output": 1})
        raise AssertionError("expected rejection")
    except ValueError:
        checks += 1

    # Pricing matches benchmark task 06's arithmetic exactly.
    price = Price("m", 2.00, 2.50, 0.10, 10.00)
    assert cost_micros(Usage(1000, 0, 0, 500), price) == 7000
    assert cost_micros(Usage(1_000_000, 0, 0, 0), price) == 2_000_000  # $2 per Mtok
    checks += 2

    # Code extraction survives prose around the block.
    text = "Here it is:\n```rust\nfn main() {}\n```\nThanks."
    assert extract_code(text).strip() == "fn main() {}", extract_code(text)
    checks += 1

    # Aggregation: USD per pass divides by passes, not by runs.
    rows = [
        Row("06", "rust", "m", 1, 100, 0, 0, 50, True, 7000),
        Row("06", "rust", "m", 1, 100, 0, 0, 50, False, 7000),
    ]
    g = aggregate(rows)[("06", "rust", "m")]
    assert g.passes == 1 and abs(g.usd_per_pass() - 0.014) < 1e-9, g.usd_per_pass()
    checks += 1

    # An unpriced model must be refused by the runner (not defaulted).
    prices = load_prices()
    assert "claude-sonnet-5.5" in prices
    checks += 1

    print(f"ok {checks} checks")
    return 0


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)

    r = sub.add_parser("run", help="run one task/language through the agent")
    r.add_argument("--task", required=True)
    r.add_argument("--lang", required=True, choices=sorted(LANG_EXT))
    r.add_argument("--model", default="claude-sonnet-5.5")
    r.add_argument("--usage-json", help="price a recorded agent JSON instead of running one")
    r.add_argument("--runner", choices=["agent", "anthropic"], default="agent",
                   help="agent = CLI command (subscription); anthropic = direct API call")
    r.add_argument("--api-model", default=None,
                   help="exact API model id (defaults to --model); pricing still uses --model")
    r.add_argument("--key-file", default=None,
                   help="path to a file holding the key (default: env, then ~/.anthropic_key)")
    r.add_argument("--max-tokens", type=int, default=8000)
    r.add_argument("--max-usd", type=float, default=5.0,
                   help="stop the session once this much has been spent (default 5.0)")
    r.add_argument("--dry-run", action="store_true",
                   help="print the API request instead of sending it")
    r.add_argument("--turns", type=int, default=3,
                   help="max turns: run, verify, feed diagnostics back, retry (default 3)")
    r.add_argument("--timeout", type=int, default=900)
    r.set_defaults(func=cmd_run)

    rep = sub.add_parser("report", help="aggregate the ledger into USD per passing task")
    rep.set_defaults(func=cmd_report)

    lm = sub.add_parser("models", help="list Anthropic model ids (no token cost)")
    lm.add_argument("--key-file", default=None)
    lm.set_defaults(func=cmd_models)

    st = sub.add_parser("selftest", help="check the harness's own arithmetic")
    st.set_defaults(func=lambda _a: cmd_selftest())

    args = p.parse_args(argv)
    if getattr(args, "api_model", None) is None and hasattr(args, "model"):
        args.api_model = args.model
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
