# Lead several screens at once

`standpoint mcp --batch` adds one tool, `standpoint_batch`. One call moves all your screens, with one act on each. Use it for jobs that do not depend on each other. Lead four screens if you are a strong model and one if you are a small one. More than four brought nothing more. A single job goes just as well with the ordinary tools.

## A call

Open all jobs in the first call. In every later call put one row for each screen that is ready.

```json
{"calls":[{"at":"a","open":"https://example.org/"},{"at":"b","open":["gedit","/home/ada/note.txt"]}]}
{"calls":[{"at":"a.1f0c22d9","clicks":["Next","Next"],"image":true},{"at":"b.77ab01c4","paste":"Ada"}]}
```

- `open` takes an address, or a program and its arguments. `look` and `close` take `true`.
- `click` takes a target ID, `key` a key such as `ctrl+s`, and `paste` a text for the field that has the caret.
- `action` takes any action of the ordinary tools: `{"kind":"type","target":ID,"text":"Ada"}` for a field or a list, `{"kind":"click_at","x":40,"y":90}` for a place in the picture. `steps` takes the steps of a Run.
- `clicks` presses up to eight buttons of a page by their exact names, as long as each change is proved. Use it only for what can be undone.
- `tab` shows a full address of the same site in a new tab.
- `"image":true` adds a picture. Opening, looking and every act in a program bring one by themselves.

## The answer

Each row has its own JSON, in your order, and its picture after it. One row can fail while the others go on.

- `at` is new each time. Copy it whole into the next row of that screen, and use only the IDs that came with it.
- `code` is `SETTLED` when the effect was seen. After `UNPROVED` the input has arrived: look, and never send it again. For any other code read `reason` and `next_action`.
- `targets` lists ID, name, role and actions. `trail` has each pressed name with its changed `[old, new]` lines, `remaining` the names that were not pressed, and `unsent` the reason.
- `"image":"same_picture"` means that nothing changed since the last picture you got.
- `"holder":"human"` means that a person has the control. Only look until they give it back. Sign-ins are theirs.
- `"sent":false` means that an old, double or wrong row stopped the whole call before anything went out. `live` has the current `at` of each screen.

When you test pages, read layout, selected states and sums in the first picture. Then take the shortest path that tells right from wrong: exact limits, the same button twice, there and back, amounts that round down, accents and spaces in one text. Look at a phone size last.

## Close

Send `"close":true` for a finished job beside the work on the others, and wait for `"state":"CLOSED"`. Save files first.

Measured with one conversation that tests twelve small web pages as a customer: Claude Opus 5.6 did 278 pages an hour on four screens and 102 one after the other. It found every fault both times, invented none and used 8 % of the tokens. Sonnet 5.6 did 245 instead of 116 and missed one fault.
In a drawing program, Godot and LibreOffice four screens were 2.3 times as quick. Haiku 5.5 gained nothing from a second screen.
