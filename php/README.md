# halogen/halogen

Open-source admin panels for Laravel.

This package is Halogen for Laravel PHP. It's under development and has no release. [Halogen](https://github.com/halogenhq/halogen) ships for Laravel Rust and Laravel Go, and the [roadmap](https://github.com/halogenhq/halogen/blob/main/roadmap/README.md) says what comes next.

A provider registers a panel. `accessFor` names the gate ability that lets a user in, which you define with `Gate::define`. A panel without one fails at boot.

```php
final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources([PostResource::class]);
    }
}
```

A resource names its model's columns and relations through the `Columns` that its methods take. PHPStan checks each one with Larastan.

```php
/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(120),
            Select::relationship($post->author->name)->required(),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title),
            TextColumn::relationship($post->author->name),
        ]);
    }
}
```

The model's policy decides each page and each write with `viewAny`, `view`, `create`, `update` and `delete`. What a policy leaves out is denied. Override `query` to narrow the records that a user reaches.

A test reads a page with `HalogenPage::from($response)`, which checks it against Halogen's contract. That takes `opis/json-schema` in your development dependencies.

## License

[MIT](LICENSE.md).
