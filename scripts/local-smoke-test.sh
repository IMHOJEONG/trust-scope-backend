#!/usr/bin/env bash
set -euo pipefail

BASE_URL="${BASE_URL:-http://127.0.0.1:4001}"
SCAN_URL="${SCAN_URL:-https://example.com}"
ORIGIN="${ORIGIN:-http://localhost:3000}"
API_TOKEN="${API_TOKEN:-local-dev-token}"
EXPECT_AUTH_FAILURE="${EXPECT_AUTH_FAILURE:-true}"
EXPECT_RATE_LIMIT="${EXPECT_RATE_LIMIT:-true}"
EXPECT_SCAN_STATUS="${EXPECT_SCAN_STATUS:-200}"
RATE_LIMIT_REQUESTS="${RATE_LIMIT_REQUESTS:-10}"

request_body=$(printf '{"url":"%s"}' "$SCAN_URL")

tmp_body() {
  mktemp
}

cleanup_file() {
  rm -f "$1"
}

print_section() {
  printf '\n[%s]\n' "$1"
}

assert_status() {
  local actual="$1"
  local expected="$2"
  local label="$3"

  if [[ "$actual" != "$expected" ]]; then
    printf 'FAIL: %s (expected %s, got %s)\n' "$label" "$expected" "$actual" >&2
    exit 1
  fi

  printf 'PASS: %s (%s)\n' "$label" "$actual"
}

health_check() {
  local body_file
  body_file=$(tmp_body)
  local status
  status=$(curl -sS -o "$body_file" -w '%{http_code}' "$BASE_URL/health")
  assert_status "$status" "200" "GET /health"
  printf 'Body: %s\n' "$(cat "$body_file")"
  cleanup_file "$body_file"
}

unauthorized_check() {
  local body_file
  body_file=$(tmp_body)
  local status
  status=$(curl -sS -o "$body_file" -w '%{http_code}' \
    -X POST "$BASE_URL/api/v1/scans" \
    -H 'Content-Type: application/json' \
    -H "Origin: $ORIGIN" \
    --data "$request_body")

  if [[ "$EXPECT_AUTH_FAILURE" == "true" ]]; then
    assert_status "$status" "401" "POST /api/v1/scans without token"
  else
    printf 'INFO: auth failure check skipped expectation, status=%s\n' "$status"
  fi

  printf 'Body: %s\n' "$(cat "$body_file")"
  cleanup_file "$body_file"
}

authorized_scan_check() {
  local body_file
  body_file=$(tmp_body)
  local status
  status=$(curl -sS -o "$body_file" -w '%{http_code}' \
    -X POST "$BASE_URL/api/v1/scans" \
    -H 'Content-Type: application/json' \
    -H "Authorization: Bearer $API_TOKEN" \
    -H "Origin: $ORIGIN" \
    --data "$request_body")

  assert_status "$status" "$EXPECT_SCAN_STATUS" "POST /api/v1/scans with token"
  printf 'Body: %s\n' "$(cat "$body_file")"
  cleanup_file "$body_file"
}

rate_limit_check() {
  if [[ "$EXPECT_RATE_LIMIT" != "true" ]]; then
    printf 'INFO: rate limit expectation skipped\n'
    return
  fi

  print_section "Rate limit check"
  printf 'Sending %s+1 requests to verify HTTP 429...\n' "$RATE_LIMIT_REQUESTS"

  local attempt=1
  local limited=0

  while [[ "$attempt" -le $((RATE_LIMIT_REQUESTS + 1)) ]]; do
    local body_file
    body_file=$(tmp_body)
    local status
    status=$(curl -sS -o "$body_file" -w '%{http_code}' \
      -X POST "$BASE_URL/api/v1/scans" \
      -H 'Content-Type: application/json' \
      -H "Authorization: Bearer $API_TOKEN" \
      -H "Origin: $ORIGIN" \
      --data "$request_body")

    printf 'Attempt %s -> HTTP %s\n' "$attempt" "$status"

    if [[ "$status" == "429" ]]; then
      printf 'Body: %s\n' "$(cat "$body_file")"
      limited=1
      cleanup_file "$body_file"
      break
    fi

    cleanup_file "$body_file"
    attempt=$((attempt + 1))
  done

  if [[ "$limited" != "1" ]]; then
    printf 'FAIL: rate limit was not triggered\n' >&2
    exit 1
  fi

  printf 'PASS: rate limit returned HTTP 429\n'
}

print_section "Health"
health_check

print_section "Unauthorized"
unauthorized_check

print_section "Authorized scan"
authorized_scan_check

rate_limit_check

print_section "Done"
printf 'Local smoke test completed successfully.\n'
