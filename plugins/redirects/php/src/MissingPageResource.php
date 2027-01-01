<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Collation;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use SortDirection;

/**
 * The addresses that visitors asked for and that the website has no page at, the most wanted first.
 *
 * @extends \Halogen\Resource<MissingPage>
 */
#[Navigation(icon: Icon::SearchX)]
final class MissingPageResource extends Resource
{
    use PlacedByPlugin;

    protected string $model = MissingPage::class;

    public function __construct(private readonly Redirects $plugin) {}

    public function modelLabel(): string
    {
        return __('missing page');
    }

    public function pluralModelLabel(): string
    {
        return __('missing pages');
    }

    public function navigationLabel(): string
    {
        return __('Missing pages');
    }

    public function recordTitle(Columns $page): Column
    {
        return $page->path;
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

    public function form(Columns $page): Form
    {
        return Form::make([]);
    }

    public function table(Columns $page): Table
    {
        return Table::make([
            TextColumn::make($page->path)->label(__('Address'))->searchable()->withoutSearchFolding()->sortable()->sortCollation(Collation::Binary)->copyable(),
            TextColumn::make($page->hits)->label(__('Visits'))->numeric(0)->sortable(),
            TextColumn::make($page->linked_from)->label(__('Linked from'))->placeholder(__('Unknown')),
            TextColumn::make($page->last_seen_at)->label(__('Last visit'))->since()->sortable(),
            TextColumn::make($page->first_seen_at)->label(__('First visit'))->since()->sortable()->toggleableHiddenByDefault(),
        ])
            ->tabs([
                Tab::make('missing')->label(__('Missing'))->filter($page->ignored_at, null),
                Tab::make('ignored')->label(__('Ignored'))->queryUsing(fn (Builder $pages) => $pages->whereNotNull('ignored_at')),
            ])
            ->defaultSort($page->hits, SortDirection::Descending)
            ->searchPlaceholder(__('Search addresses'))
            ->recordActions([AddRedirect::class, IgnorePage::class, ShowPageAgain::class, DeleteAction::make()])
            ->toolbarActions([AddRedirects::class, ActionGroup::make([DeleteBulkAction::make()])])
            ->emptyStateHeading(__('No missing pages'))
            ->emptyStateDescription(__('An address that the website has no page at comes here once somebody asks for it.'))
            ->emptyStateIcon(Icon::CircleCheck);
    }

    public function ai(Columns $page): AiAccess
    {
        return AiAccess::read()->description('The addresses that visitors asked for and that the website has no page at.');
    }
}
