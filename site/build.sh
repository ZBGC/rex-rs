#!/bin/sh
# Builds the website of the docs in target/site. It needs mdbook 0.5 and python3.
set -eu
cd "$(dirname "$0")/.."
python3 site/functions.py
mdbook build
# For agents: everything in one file.
cp llms.txt target/site/llms.txt
{
  echo "# Rex blocks: all docs in one file"
  sed -n 's/.*](\(.*\.md\)).*/\1/p' docs/SUMMARY.md | while read -r page; do
    printf '\n\n<!-- %s -->\n\n' "$page"
    cat "docs/$page"
  done
} > target/site/llms-full.txt
python3 site/check.py
