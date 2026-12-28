# S7: how a PHP field names its column (2026-12-23)

- **Task:** P78 T78.3
- **Question:** how does a PHP declaration name a column or a relation, so that a wrong one is refused in analysis, at boot and in tests?
- **Tested against:** PHP 8.5.12, `laravel/framework` 13.47.0, PHPStan 2.4.0, Larastan 3.16.0, Pint 1.32.4 and Testbench 11.4.0, on a Mac mini under load.
- **Result:** GO, with a different spelling than P78 proposed. A field takes `$post->title`, not `'title'`. The three checks stay.

## Recommendation

`form()` and `table()` take a `Columns` of the resource's model. Reading a property of it names a column or a relation, and reading a property of a relation names a column of the related model. It's Go's probe (`func(p *models.Post)`, `&p.Title`) in PHP.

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
            Toggle::make($post->featured),
        ]);
    }
}
```

- **At runtime** `Columns::__get` returns a `Column` with the name, or a `Relation` where the model declares a method with a relation's return type. No model is subclassed and no attribute is read, so P78's reason against a probe doesn't hold for this one.
- **In analysis** one `PropertiesClassReflectionExtension` gives `$post->title` the type `Column<Post, string>`, and `$post->author->name` the type `RelatedColumn<BelongsTo<User, Post>, string>`. A builder says what it takes in its `@param`, such as `Column<Model, bool>`, and PHPStan's own argument check does the rest. There is no custom rule to maintain, and a plugin's field gets the check by writing its `@param`.
- **The parameter needs no annotation.** PHPStan reads its type from `Resource::form()` through `@extends`.

## What each check catches

`php/tests/Fixtures/Faults/PostResource.php` holds eleven mistakes. Each line there names the error that analysis must give, and `php/tests` asserts the boot's.

| Mistake | Analysis | Boot, no query | With the tables |
|---|---|---|---|
| A misspelt column | yes | no | yes |
| A JSON column in a text input | yes | yes, by its cast | yes |
| A text column in a toggle | yes | no, it has no cast | yes |
| A `HasMany` where a select needs a `BelongsTo` | yes | yes | yes |
| A misspelt column of the related model | yes | no | yes |
| A property that PHP declares (`$post->exists`) | yes | no | yes |
| A misspelt column whose name a helper computes | yes | no | yes |
| A count (`$post->comments_count`) | yes | no | yes |
| A relation that the model lacks | yes | yes | yes |
| A date in a boolean column | yes | yes, by its cast | yes |
| An ability that the policy lacks | **no** | yes | yes |
| **Caught** | **10** | **5** | **11** |

- The check collects every problem and throws once. A relation given where a column goes is a `TypeError` in PHP itself. The check reports it with its line, but the other problems of that form or table wait for the next run.
- Analysis also refuses a `$model` that isn't the class in `@extends`, and a wrong column inside a nested schema whose closure takes a `Columns` of the related model.
- A helper that takes `Columns` without its `<Post>` fails closed: every property it reads is refused.

## Strings, built beside it

P78 proposed `TextInput::make('title')` with a rule over the resource's model. Two rules were tried in a scratch directory, on the same mistakes.

| | A rule on each `make()` call | A rule on `Form::make([...])`, with the name kept in the field's type | `Columns` |
|---|---|---|---|
| In the resource's class | catches | catches | catches |
| In a class of shared fields | **misses**, no model in scope | catches only with the names repeated in `@return` | catches |
| In a nested schema of a relation | **refuses correct columns**, since it checks them against the outer model | misses | catches |
| After one spread of a `list<Field>` | catches | **reports nothing for the whole form** | catches |
| In a plugin's own field | the rule needs a list of every field | the field needs a template for its name | its `@param` |

A string carries no model, so the rule has to guess it from where the call stands. That guess fails where an admin panel's code grows: shared fields and nested schemas.

## What it needs from PHPStan and Larastan

- Only `@api` types of PHPStan: `PropertiesClassReflectionExtension`, `PropertyReflection`, `ClassReflection`, `Type` and `GenericObjectType`. Larastan's classes are `@internal`, and Halogen names none. It asks PHPStan for the model's property, and Larastan answers.
- **Level 5 or higher.** Level 2 reports names, and level 5 reports types and relation kinds.
- **`parseModelCastsMethod: true`** in the host's `phpstan.neon`. Larastan reads `casts()` only with it. Without it a JSON column passes as text. `halogen:doctor` should check both settings.
- A model whose table no migration in the application creates needs `@property` tags. They work without Larastan's schema.
- A renamed column in a migration is reported on the next run with a warm result cache.

## Cost to a host

| | Measured |
|---|---|
| In each resource | One `@extends` line, as Laravel's factories have |
| Analysis of 50 resources with 1,750 columns, no cache | 3.1 to 4.1 s, against 2.8 to 3.0 s for one resource and 2.4 to 3.1 s for the same 50 in strings |
| Building one resource of 35 columns on a request, opcache on | 92 µs, median of 25 |
| Building 50 on a request | 600 µs, 12 µs each |
| The boot check of 1 and of 50 | 1.0 ms and 17 ms |
| The check with the tables of 1 and of 50, on SQLite, three tables | 1.4 ms and 19.5 ms |

PHP's built-in server answered the requests, a single process with opcache as an FPM worker is. FPM and Octane themselves weren't run. In a process that has the classes loaded, as Octane's is, a resource takes the 12 µs. PostgreSQL and MySQL weren't measured. Each table costs them one query.

## What failed

- **Returning a relation's type as the model declares it.** `BelongsTo<User, $this>` resolved `$this` to `Columns`. Asking the model's `Type` for the method, rather than its class reflection, gives `BelongsTo<User, Post>`.
- **`Column<Post, string|null>`.** Below level 7 PHPStan passes two types that share a `null`, so a nullable date passed for a boolean. The extension leaves `null` out.
- **`@extends Resource<Post>`.** Pint's Laravel preset takes `Resource` for PHP's `resource` type and writes `resource<Post>`. PHPStan still reads it, but it's wrong to look at. Pint leaves `\Halogen\Resource<Post>` alone, so the generators and the docs write that.
- **A plain property on `Columns` or `Relation`** hides the model's column of that name. Each keeps one, with an underscore.
- **Calling a method to learn whether it's a relation.** It could do anything. A relation needs its return type declared, and the boot check says so.

## Rejected

- **Strings with a rule:** above.
- **`$form->textInput('title')` over Larastan's `model-property<Post>`:** a plugin can't add a method, the type checks names and not values, and Larastan calls its rule beta. Read, not built.
- **`#[Column]` attributes, typed properties and generated column classes:** P78's reasons stand.

## What it doesn't give

- **Completion in an editor.** Intelephense 1.18.5 completes nothing after `$post->`, even with `@mixin TModel`. PhpStorm wasn't tried. A string has none either.
- **Abilities in analysis.** `visibleFor('viewFee')` is checked at boot.
- **Relations added with `resolveRelationUsing()`,** nested relations (`$post->author->company->name`) and paths into JSON. PH1 decides each.

## Changes to P78

1. A declaration names its columns through `Columns`, as the maintainer decided on 2026-12-23 (D92).
2. The boot check alone misses a misspelt column. In debug mode, check the resource that a request serves against its tables too, once PostgreSQL's cost is measured.
3. `php/composer.lock` is committed, against P78's Layout. With no lock, a pull request resolves whatever came out that day. Eight of the locked packages are under a week old because older releases have advisories, and Composer refuses those.
