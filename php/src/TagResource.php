<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Spatie\Tags\Tag;

/**
 * The page of the tags of one type. Extend it, and the class's name gives the page its URL and its labels:
 *
 *     final class TopicResource extends TagResource
 *     {
 *         protected ?string $type = 'topic';
 *     }
 *
 * The policy of the tag's model decides who opens it, and who renames, orders and deletes the tags. A field creates them.
 *
 * @extends \Halogen\Resource<Tag>
 */
abstract class TagResource extends Resource
{
    /** Null for the tags without one. */
    protected ?string $type = null;

    public function __construct()
    {
        $this->model = TagNames::model();
    }

    public function slug(): string
    {
        return Str::kebab(Str::pluralStudly($this->tagName()));
    }

    public function modelLabel(): string
    {
        return trans()->string(Str::lower(Str::headline($this->tagName())));
    }

    public function pluralModelLabel(): string
    {
        return trans()->string(Str::lower(Str::headline(Str::pluralStudly($this->tagName()))));
    }

    public function navigationLabel(): string
    {
        return trans()->string(Str::headline(Str::pluralStudly($this->tagName())));
    }

    public function navigationIcon(): Icon
    {
        return Icon::Tags;
    }

    /** `query()` keeps the tenant's tags. */
    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    public function query(Builder $query): Builder
    {
        return $query->where($query->qualifyColumn('type'), TagNames::stored($this->type));
    }

    public function recordTitleUsing(Model $record): string
    {
        return TagNames::of($record);
    }

    public function form(Columns $tag): Form
    {
        return Form::make([]);
    }

    public function table(Columns $tag): Table
    {
        $order = $tag->order_column; // @phpstan-ignore property.notFound (Of Spatie's migration.)

        return Table::make([
            // @phpstan-ignore property.notFound (Of Spatie's migration.)
            TextColumn::computed('name', TagNames::of(...))->label(__('Name'))->searchableBy($tag->name),
            TextColumn::loaded('records', $this->carried(...))->label(__('Records')),
        ])
            ->searchUsing(fn (Builder $tags, string $text) => TagNames::search($tags, $text))
            ->withoutPagination()
            ->defaultSort($order)
            ->reorderable($order)
            ->recordActions([RenameTag::class, DeleteAction::make()])
            ->toolbarActions([DeleteBulkAction::make()]);
    }

    private function tagName(): string
    {
        return Str::beforeLast(class_basename(static::class), 'Resource');
    }

    /**
     * @param  Collection<int, Tag>  $tags
     * @return iterable<array-key, int>
     */
    private function carried(Collection $tags): iterable
    {
        $counts = (new $this->model)->getConnection()->table(config()->string('tags.taggable.table_name', 'taggables'))
            ->whereIn('tag_id', $tags->modelKeys())->groupBy('tag_id')->selectRaw('tag_id, count(*) as records')->pluck('records', 'tag_id');

        return $tags->toBase()->mapWithKeys(fn (Tag $tag): array => [$tag->getKey() => (int) $counts->get($tag->getKey(), 0)]);
    }
}
