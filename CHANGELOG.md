# Changelog

## 0.2.0

- Added the `rexkit-review` and `rexkit-chat` blocks.
- `rexkit-cli`: `rexkit new NAME --lua` makes a block that needs no compiler.
- `rexkit-api`: `RexClient::methods` has a typed method for each part of Rex's API that has schemas. A call for a session no longer fails when the client is set to use another.
- `rexkit-block`: widgets, background processes, options, resizing, pasting, and calls to Rex's API.
- Fixed: a block installed on Windows didn't load.
- The `pet` example is now `dev.rexkit.pet.cat`. Rex loads only one plugin for each prefix, and it shared one with the usage block.

Breaking changes:

- `rexkit-api`: `list_methods` returns full descriptors, and `describe_method` returns an `Option`. `ApiMethodSummary`, `parse_api_list_table`, and `parse_api_describe` are gone.
- `rexkit-block`: `BlockRequest`, `BlockResponse`, and `AgentStatus` have new fields.

## 0.1.0

First release.
