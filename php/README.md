# halogen/tags

The tags of [spatie/laravel-tags](https://spatie.be/docs/laravel-tags) in a [Halogen](https://github.com/halogenhq/halogen) panel. A field writes the tags of one type of a record, a column, an entry and two filters read them, and a page of each type lists its tags. The [repository's README](../README.md) says how it keeps tenants apart and where the languages differ.

laravel-tags itself keeps the tags, their translated names and slugs, their types and their order, and takes a record's tags off it when the record is deleted. The plugin changes none of it.

## Installation

```shell
composer require halogen/tags
php artisan vendor:publish --provider="Spatie\Tags\TagsServiceProvider" --tag="tags-migrations"
php artisan migrate
```

Add Spatie's `HasTags` trait to each model that carries tags, and the plugin to the panel, in its provider:

```php
use Halogen\Tags\TagsPlugin;

return Panel::make('admin')
    ->resources([MeetupResource::class, TopicResource::class])
    ->plugins([TagsPlugin::make()]);
```

A tag needs an integer key, as in Spatie's migration. The panel refuses to boot with another.

## The field, the column and the filters

`Tags::ofType('topic')` names one type of tags, and `Tags::untyped()` those without one:

```php
use Halogen\Tags\Tags;

private static function topics(): Tags
{
    return Tags::ofType('topic')->createsTagsFor('create');
}

public function form(Columns $meetup): Form
{
    return Form::make([
        TextInput::make($meetup->title),
        self::topics()->input($meetup->input('topics'))->label('Topics'),
    ]);
}

public function table(Columns $meetup): Table
{
    return Table::make([TextColumn::make($meetup->title), self::topics()->column('topic_names')])
        ->filters([self::topics()->filter('topics')]);
}

public function infolist(Columns $meetup): Infolist
{
    return Infolist::make([self::topics()->entry('topic_names')]);
}
```

- `input()` returns a field with every setter of a field. Its value is `[['id' => 3, 'name' => 'PHP']]`, and a new tag is `['name' => 'ai']`, which the save creates in the saving user's locale. It refuses a tag of another type at its place, as `topics.0`, and leaves the record's other types alone.
- `createsTagsFor('create')` asks the policy of the tag's model, or the gate, who creates a tag by its name. Without it everyone chooses among the tags that exist.
- `column()` and `entry()` show the names as badges, read for a page's records at once.
- `filter()` keeps the records with any of the chosen tags, and `filterMatchingAll()` those with every one of them.
- A `ReplicateAction` gives the copy the source's tags. `ImportColumn::make($meetup->input('topics'))` takes a cell of names separated by commas.

## The page of a type

Extend `TagResource` for each type whose tags you manage, and add it to the panel's `resources()`:

```php
use Halogen\Tags\TagResource;

final class TopicResource extends TagResource
{
    protected ?string $type = 'topic';
}
```

It is a resource like your others: its class name gives it `/admin/topics` and its labels, and it overrides `navigationGroup()`, `navigationSort()` or `cluster()` as they do. It lists the type's tags in their order, which a drag changes, with how many records carry each. **Rename** names a tag in each language, and refuses a name that another tag of the type has. **Delete** takes the tag off every record.

A policy of the tag's model decides who opens the page, renames, orders and deletes. Laravel finds none for a package's model by itself, so register yours, without which nobody does:

```php
use Illuminate\Support\Facades\Gate;
use Spatie\Tags\Tag;

Gate::policy(Tag::class, TagPolicy::class);
```

A model of your own in `config/tags.php` takes its own policy, and the plugin reads it wherever it reads a tag.

## Tenants

Spatie's table has no tenant, so under one each type is the tenant's own, stored as `topic:publication:3` from the tenant's morph class and key. `sharedTypes()` keeps one set of a type for every tenant, and `sharedUntyped()` the tags without a type:

```php
TagsPlugin::make()->sharedTypes('language')
```

A page of a shared type changes every tenant's tags, so list it only where each user who may open it may do that. Code of your own reads a tenant's tags by the stored type.

Set a morph map before the first tag, as `topic:publication:3` changes with the class's name otherwise.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's `lang/<locale>.json`, which comes before the plugin's:

```json
{
    "Rename the tag": "Cambiar el nombre de la etiqueta"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

## Compatibility

| halogen/halogen | halogen/tags |
|---|---|
| dev-main | dev-main |

## Development

The repository's root holds `composer.json`, which installs into `php/vendor`. No release of Halogen has what the package needs yet, so it reads a checkout of [Halogen's repository](https://github.com/halogenhq/halogen) in `.halogen`, at the commit that the `php` workflow names. `dist`, `lang` and `resources/js` are what `ui/` builds, so change them there.

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
DB_CONNECTION=pgsql DB_DATABASE=tags vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
