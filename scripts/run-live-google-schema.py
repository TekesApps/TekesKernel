#!/usr/bin/env python3
"""Run live Google Generation / Interactions schema and feature gates with production encoding."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess

SCENARIO_TESTS = {
    'union': ('google_generation_v1', 'google_accepts_legacy_nullable_union_tool_schema'),
    'thinking': ('google_generation_v1', 'google_thinking_tool_result_preserves_signature'),
    'generation-features': ('google_generation_v1', 'google_generation_gemini4_latest_features_live'),
    'interactions-features': ('google_interactions_v1', 'google_interactions_gemini4_latest_features_live'),
    'auto-title': ('google_generation_v1', 'google_auto_title_eligible_models_live'),
}

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--scenario', choices=[*SCENARIO_TESTS, 'all'], default='union')
parser.add_argument('--provider-id', default=None, help='Optional exact provider.id to select')
parser.add_argument('--config', type=Path, default=os.environ.get('TEKES_PROVIDERS_CONFIG'), required='TEKES_PROVIDERS_CONFIG' not in os.environ, help='providers.json (default: $TEKES_PROVIDERS_CONFIG)')
parser.add_argument('--keys', type=Path, default=os.environ.get('TEKES_LIVE_KEYS_FILE'), required='TEKES_LIVE_KEYS_FILE' not in os.environ, help='Key file (default: $TEKES_LIVE_KEYS_FILE)')
args = parser.parse_args()

all_providers = json.loads(args.config.read_text())['providers']
secrets = dict(re.findall(r'^\s*"([\w-]+)"\s*:\s*"([^"\r\n]+)"', args.keys.read_text(), re.M)) if args.keys.exists() else {}

scenarios = list(SCENARIO_TESTS) if args.scenario == 'all' else [args.scenario]
args.output.mkdir(parents=True, exist_ok=False)

overall_passed = True
for scenario in scenarios:
    expected_dialect, test_name = SCENARIO_TESTS[scenario]
    matches = [p for p in all_providers if p['dialect'] == expected_dialect]
    if args.provider_id:
        matches = [p for p in matches if p['id'] == args.provider_id]
    if len(matches) != 1:
        raise SystemExit(f'Expected one configured {expected_dialect} provider for {scenario}, got {len(matches)}')
    provider = matches[0]
    if provider.get('gateway_translation') == 'cloudflare-native-google':
        key = os.environ.get('TEKES_KERNEL_LIVE_KEY') or secrets.get('cloudflare')
    else:
        key = os.environ.get('TEKES_KERNEL_LIVE_KEY') or secrets.get('googleKey')
    out_dir = args.output if args.scenario != 'all' else args.output / scenario
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / 'provider.json').write_text(json.dumps(provider, indent=2))
    if not key:
        (out_dir / 'receipt.json').write_text(json.dumps({'status': 'blocked_missing_credential'}))
        raise SystemExit(1)
    env = dict(os.environ, TEKES_SCHEMA_OUTPUT=str(out_dir.resolve()), TEKES_SCHEMA_KEY=key)
    run = subprocess.run(
        ['cargo', 'test', '-p', 'provider', '--locked', '--test', 'live_google_schema', '--', '--ignored', '--exact', test_name, '--nocapture'],
        cwd=Path(__file__).resolve().parents[1], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    log = run.stdout.decode(errors='replace')
    for secret in [key, *secrets.values()]:
        if len(secret) > 8:
            log = log.replace(secret, '[REDACTED]')
    (out_dir / 'test.log').write_text(log)
    passed = run.returncode == 0 and '1 passed' in log and (out_dir / 'receipt.json').exists()
    print(f'{scenario}: {"passed" if passed else "failed: inspect retained test.log"}')
    if not passed:
        overall_passed = False

raise SystemExit(0 if overall_passed else 1)
