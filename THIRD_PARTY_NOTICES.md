# Third-Party Notices

AppLook incorporates and adapts data and ideas from the following open-source projects:

## LibChecker-Rules

- **Project**: [LibChecker/LibChecker-Rules](https://github.com/LibChecker/LibChecker-Rules)
- **License**: Apache License, Version 2.0 (Apache-2.0)
- **Usage**: AppLook bundles a compressed offline snapshot of the community-maintained library identification rules and bilingual (`zh-Hans` / `en`) library descriptions (`crates/applook-core/assets/libchecker_rules.json.deflate`), synchronized via `scripts/sync_libchecker_rules.py`, to enable offline SDK/library recognition and interactive detail inspection inside sandboxed Quick Look previews.

```text
Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```
