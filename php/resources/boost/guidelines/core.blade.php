## Halogen

- Halogen builds admin panels. A panel is a service provider, usually `app/Providers/AdminPanelProvider.php`, and its resources and pages are in `app/Admin`. A panel with `discover(app_path('Admin'))` finds them by itself. Any other lists them in `resources()` and `pages()`.
- Activate the `halogen-development` skill before you write or change a panel, a resource, a form, a table, an infolist, an action, a widget or a test of one.
- Generate a class with `php artisan make:halogen-*`. Each command takes `--help`.
- Read the docs of the installed version before you use a builder. They are Markdown files in `vendor/halogen/halogen/docs`, which its `README.md` lists. When the tools of the `halogen` MCP server are there, `search-docs` searches them. `php artisan halogen:mcp` starts the server.
- The model's policy decides who sees and changes what. Hiding a field isn't a permission.
