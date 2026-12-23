<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\RelationManagers\SectionComments;
use App\Models\Category;
use Halogen\Action\ActionGroup;
use Halogen\Action\ClientAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\ColorPicker;
use Halogen\Form\Form;
use Halogen\Form\IconPicker;
use Halogen\Form\RuleKind;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Table\ColorColumn;
use Halogen\Table\IconColumn;
use Halogen\Table\SparklineColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Query\Builder;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function isSimple(): bool
    {
        return true;
    }

    public function tenantOwnershipRelationship(Columns $category): Relation
    {
        return $category->publication;
    }

    public function navigationGroup(): string
    {
        return Desk::Newsroom->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Folder;
    }

    public function navigationSort(): int
    {
        return 3;
    }

    public function navigationParentItem(): string
    {
        return PostResource::class;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)
                ->required()
                ->maxLength(255)
                ->uniqueWhere(fn (Builder $query) => $query->whereNull('parent_id'))
                ->validationMessage(RuleKind::Unique, __('A top-level category already has this :attribute.')),
            TextInput::make($category->slug)
                ->deriveFrom($category->name, Derive::Slug)
                ->hint(__('Follows the name until you edit it'))
                // A renamed section takes a slug of its new name again.
                ->hintAction(ClientAction::set('Generate from name', $category->slug, $category->name, Derive::Slug)->label(__('Generate from name')))
                ->prefix('/categories/')
                ->required()
                ->maxLength(255)
                // What a name's slug writes: the lowercase letters, marks and digits of any script.
                ->regex('^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$')
                ->notOneOf('feed', 'search', 'admin')
                ->unique()
                ->liveValidation(),
            TreeSelect::relationship($category->parent->name, $category->parent->parent_id)->label(__('Parent'))->nullable()->ignoreRecord(),
            // The palette of the website's theme.
            ColorPicker::make($category->color)
                ->nullable()
                ->swatches('#1d4ed8', '#0891b2', '#7c3aed', '#16a34a', '#0d9488', '#ea580c', '#db2777')
                ->helperText(__("The section's accent on the website.")),
            IconPicker::make($category->icon)->nullable()->helperText(__("Shown beside the section in the website's menu.")),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            IconColumn::make($category->icon),
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::make($category->slug),
            ColorColumn::make($category->color)->label(__('Accent'))->copyable(),
            TextColumn::count($category->posts)->label(__('Posts'))->sortable(),
            SparklineColumn::trend($category->posts->published_at)->per(Interval::Week)->last(12)->label(__('Posts per week')),
        ])->defaultSort($category->position)->clientSide()->reorderable($category->position)->recordActions([ActionGroup::make([
            ViewAction::make()->inModal(),
            UrlAction::make('Comments')
                ->label(__('Comments'))
                ->icon(Icon::MessageSquare)
                ->urlUsing(fn (Category $category): string => self::relationUrl($category, SectionComments::class)),
            EditAction::make(),
            DeleteAction::make(),
        ])]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::relation(SectionComments::class)];
    }
}
