<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\IconPicker;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\RelationGroup;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Series> */
class SeriesResource extends Resource
{
    public const array BEATS = ['news' => ['local' => 'Local', 'world' => 'World'], 'culture' => ['film' => 'Film', 'music' => 'Music']];

    public const array CITIES = ['hanoi' => 'Hanoi', 'hue' => 'Hue', 'oslo' => 'Oslo'];

    protected string $model = Series::class;

    public function tenantOwnershipRelationship(Columns $series): Relation
    {
        return $series->publication;
    }

    public function recordTitle(Columns $series): Column
    {
        return $series->title;
    }

    public function formLocked(Model $series): ?string
    {
        return $series->title === 'Archived' ? 'It is in the archive.' : null;
    }

    public function relationManagers(): array
    {
        return [RelationGroup::make('Filed under', [SeriesTags::class])];
    }

    public function form(Columns $series): Form
    {
        return Form::make([
            TextInput::make($series->title)->required()->maxLength(120),
            Select::relationship($series->issue->title)->nullable()->searchable()->visibleFor('choose')
                ->queryUsing(fn ($issues) => $issues->where('title', '!=', 'Withdrawn')->orWhere('note', 'reopened'))
                ->searchableColumns($series->issue->title, $series->issue->note)
                ->optionLabelUsing(fn (Issue $issue): string => "Issue: {$issue->title}")
                ->optionDescriptionUsing(fn ($issue) => $issue->note)
                ->createOptionFormUsing(fn ($issue) => Form::make([TextInput::make($issue->title)->required()->maxLength(120), TextInput::make($issue->note)->nullable()]))
                ->editOptionForm()
                ->tableSelect(),
            TreeSelect::relationship($series->parent->title, $series->parent->parent_id)->nullable()->ignoreRecord(),
            Select::belongsToMany($series->tags->name)->maxItems(3)->pivotData(['source' => 'panel'])->createOptionForm()->tableSelect(),
            CheckboxList::belongsToMany($series->editors->name),
            MorphToSelect::make($series->lead, [
                MorphType::make(Article::class, fn (Columns $article) => $article->title)->tableSelect(),
                MorphType::make(Venue::class, fn (Columns $venue) => $venue->name)->label('Place')->createOptionForm()->editOptionForm(),
            ])->nullable(),
            Select::make($series->desk)->options(['news' => 'News', 'culture' => 'Culture'])->default('news'),
            Select::make($series->beat)->nullable()->optionsUsing(fn (string $desk): array => self::BEATS[$desk] ?? [], $series->desk),
            Select::make($series->city)->nullable()
                ->searchResultsUsing(fn (string $search): array => array_filter(self::CITIES, fn (string $city): bool => $search === '' || stripos($city, $search) !== false))
                ->optionLabelsUsing(fn (array $cities): array => array_intersect_key(self::CITIES, array_flip($cities))),
            IconPicker::make($series->icon)->nullable(),
        ]);
    }

    public function table(Columns $series): Table
    {
        return Table::make([TextColumn::make($series->title)->searchable()]);
    }
}
