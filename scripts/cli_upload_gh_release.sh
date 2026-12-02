#!/bin/sh
set -eu

cd ./packages/core/

for abi in darwin-arm64 darwin-x64; do
  worker="artifacts_cli/swcx-worker-$abi"
  cli="artifacts_cli/swc-$abi"
  test -f "$worker" && test -f "$cli" && cmp -s "$worker" "$cli" || {
    echo "Missing or mismatched worker release asset: $worker" >&2
    exit 1
  }
done

# Only create a release for an existing tag; never replace existing assets.
if ! gh release view "$RELEASE_VERSION" >/dev/null; then
  case "$RELEASE_VERSION" in
    *alpha*|*beta*|*rc*) gh release create "$RELEASE_VERSION" --verify-tag --title "$RELEASE_VERSION" --prerelease ;;
    *) gh release create "$RELEASE_VERSION" --verify-tag --title "$RELEASE_VERSION" ;;
  esac
fi

select_asset() {
  asset_path=${1%%.*}
  if [ -f "$asset_path" ]; then
    :
  elif [ -f "$asset_path.exe" ]; then
    asset_path="$asset_path.exe"
  else
    return 1
  fi
  asset=${asset_path##*/}
}

verify_dir=$(mktemp -d)
trap 'rm -rf "$verify_dir"' 0
uploaded=$(gh release view "$RELEASE_VERSION" --json assets --jq '.assets[].name')

# Check every existing asset before writing any new ones.
for filename in artifacts_cli/*; do
  if ! select_asset "$filename"; then
    continue
  fi
  if printf '%s\n' "$uploaded" | grep -Fxq "$asset"; then
    gh release download "$RELEASE_VERSION" --pattern "$asset" --dir "$verify_dir"
    if ! cmp -s "$asset_path" "$verify_dir/$asset"; then
      echo "Release asset differs from local build: $asset" >&2
      exit 1
    fi
  fi
done

# Naive substitution to napi artifacts for the cli binary.
for filename in artifacts_cli/*; do
  if ! select_asset "$filename"; then
    continue
  fi
  if printf '%s\n' "$uploaded" | grep -Fxq "$asset"; then
    continue
  fi
  echo "Trying to upload $asset_path"
  case "$asset_path" in
    *.exe) ;;
    *) chmod +x "$asset_path" ;;
  esac
  if ! gh release upload "$RELEASE_VERSION" "$asset_path"; then
    # Another publisher may have uploaded it since the inventory was read.
    current=$(gh release view "$RELEASE_VERSION" --json assets --jq '.assets[].name')
    if ! printf '%s\n' "$current" | grep -Fxq "$asset"; then
      echo "Failed to upload release asset: $asset" >&2
      exit 1
    fi
    gh release download "$RELEASE_VERSION" --pattern "$asset" --dir "$verify_dir"
    if ! cmp -s "$asset_path" "$verify_dir/$asset"; then
      echo "Release asset differs from local build: $asset" >&2
      exit 1
    fi
  fi
done

uploaded=$(gh release view "$RELEASE_VERSION" --json assets --jq '.assets[].name')
for asset in swcx-worker-darwin-arm64 swcx-worker-darwin-x64; do
  if ! printf '%s\n' "$uploaded" | grep -Fxq "$asset"; then
    echo "Missing worker release asset: $asset" >&2
    exit 1
  fi
  if [ ! -f "$verify_dir/$asset" ]; then
    gh release download "$RELEASE_VERSION" --pattern "$asset" --dir "$verify_dir"
  fi
  if ! cmp -s "artifacts_cli/$asset" "$verify_dir/$asset"; then
    echo "Worker release asset differs from local build: $asset" >&2
    exit 1
  fi
done
