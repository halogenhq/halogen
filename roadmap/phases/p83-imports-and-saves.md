# P83: Imports, saves and lists that hold at the edges

- **Status:** in progress
- **Milestone:** 0.10.1 for the fixes that change no API and no documented result, 0.11.0 for the rest
- **Depends on:** nothing
- **Goal:** what a person typed, uploaded or put in a file is stored as they meant it, once, or refused in words that they can act on.

It comes from a study of the faults that people report to other admin panels, each one checked in Halogen's code on 2026-12-31. Every fix starts with a test that fails. The behaviour is the same in every language and renderer.

| Task | Scope | Release | Status |
|---|---|---|---|
| T83.1 | **A row that the database refuses fails alone** in an import. A deadlock, a lock timeout and a lost connection run the chunk again. | 0.10.1 | done |
| T83.2 | **The file of failed rows goes back in.** It leaves out the sensitive columns and an old Error column, and the mark that protects a cell isn't stored. | 0.10.1 | done |
| T83.3 | **An import takes one match or none** for a record and a related record, and says that several match. | 0.10.1 | done |
| T83.4 | **A cell means the same in every language:** amounts in minor units, dates with a time, booleans, labels, and headers in capitals. An export of each kind of value goes back in. | 0.11.0 | done |
| T83.5 | **The encoding of a CSV file, and relations to several records** in an import. | 0.11.0 | done |
| T83.6 | **What the database refuses gets words** on create, edit, a cell and restore, in place of the error page. | 0.11.0 | done |
| T83.7 | **A record that joins an ordered list or a tree gets the last place.** | 0.11.0 | done |
| T83.8 | **Related items are deleted before others are written,** rich text that nobody touched isn't written, and `allow_duplicates` goes from Rust and Go. | 0.11.0 | done |
| T83.9 | **A create whose answer is lost isn't sent again by itself,** and a save waits for a live answer that failed. | 0.10.1 | done |
| T83.10 | **Two quick changes of a list both count.** | 0.10.1 | done |
| T83.11 | **An upload belongs to the form,** so it follows its item and outlives a step of a wizard. | 0.10.1 | done |
| T83.12 | **The browser's Back shows what was saved.** | 0.11.0 | done |
| T83.13 | **Fields keep what they don't show:** the time behind a day in PHP, a number cell with text that can't be read, and a key and value field that holds numbers. | 0.10.1 | done |
| T83.14 | **"Isn't" keeps the records without a value** in the query builder. | 0.11.0 | done |
| T83.15 | **Go 1.27.5,** whose time zones pass the end of a leap year. | 0.10.1 | done |
| T83.16 | **The Activity page exports what it shows,** to those who may. | 0.11.0 | todo |
| T83.17 | **Smaller ones:** `nofollow`, copying without HTTPS, Ctrl+B on other keyboards, the count of a selection, typing after a quick save, and a search with a broken character. | 0.11.0 | done |
