# halogen/halogen

Open-source admin panels for Laravel.

This package will be Halogen for Laravel PHP. It's under development, has no release, and can't run a panel yet. [Halogen](https://github.com/halogenhq/halogen) ships for Laravel Rust and Laravel Go, and the [roadmap](https://github.com/halogenhq/halogen/blob/main/roadmap/README.md) says what comes next.

A resource names its model's columns and relations through the `Columns` that its methods take. PHPStan checks each one with Larastan.

```php
/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title),
            Select::relationship($post->author->name),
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

## License

[MIT](LICENSE.md).
