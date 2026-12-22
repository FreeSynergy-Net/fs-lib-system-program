# Open work – fs-lib-system-program

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. Native package path refuses to write on Windows · the private file writer returns Unsupported on Windows and writes nothing; Windows is an always-on target (decision needed)
- [ ] 21.12. Pkexec start keeps inherited environment · apart from LC_ALL and PATH the environment of the pkexec start is inherited; no real pkexec run has been done (decision needed)
- [ ] 21.12. Same user can swap the private file while the admin prompt is open · known limit: the check reads the same swappable file before the root run; a root-side helper that measures again is an idea, not built (decision needed)
- [ ] 23.12. K1 (advisor 3) the public `Ended.code/out` and `NotStarted(pub String)` are bare primitives (§7a.7): typed outcome objects at the next breaking release
- [ ] 23.12. K2 (advisor 3) a kit row: an existing folder with a foreign owner is refused (fails closed today through `set_permissions`, but is not stated)
- [ ] 23.12. Re-pin the CI callers to the current reviewed fs-tool-release in the next push (advisor 1)
