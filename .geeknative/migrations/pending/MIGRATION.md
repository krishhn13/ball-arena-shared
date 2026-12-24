# Pending agent-assisted migrations

GeekNative does **not** invoke Cursor, Claude, Gemini, or any other agent.
Ask your coding agent to read this file and apply each migration on **iOS, Android, and web**.

When a migration is done in the project, mark it complete yourself:

```sh
npx geeknative migrate --complete <id>
```

Do not treat this file as proof of completion. Generating or updating it only marks migrations as **prepared**.

## `selective-view-models`: Read generated view models by field instead of the all-fields web hook

**Objective:** After make gen, web screens call the generated provider, selector, and actions. Hot Android screens collect per-field StateFlows. iOS screens keep reading view model properties.

**Platforms:** web, android

### Required changes

- On web, replace every `use<Name>ViewModel()` call. Wrap the screen in `<Name>ViewModelProvider`. Read fields with `use<Name>State((state) => state.field)`. Call actions from `use<Name>Actions()`.
- Keep `perform<Name>Action`, the repository interface, and stored-input queries. Those exports stay.
- A selector returns a field or a primitive. Do not return a new object from the selector.
- Keep high-frequency data such as animation frames out of React state. Draw that data from a loop, and subscribe only to the fields the tree displays.
- On Android, a hot screen collects the generated field `StateFlow`s. Collecting `uiState` still recomposes when any field changes. Simple screens may keep collecting `uiState`.
- iOS screens keep reading `viewModel.field`. The generated view model now stores each field, so a view updates only for the fields it reads.

### Validation

- `make gen` leaves no unexpected generated diffs after the screen edits.
- `make check` passes on every platform in `contracts/app.json`.

### Additional notes

Generated view models are replaced by `make gen`. Screens, tests, and hand-written bridges are project-owned. Delete a local selector bridge once the screen uses the generated hooks.
