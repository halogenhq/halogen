<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordLinks;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\PageHeading;
use Halogen\Table\Collation;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/**
 * The website's redirects: those that renamed records keep, and those added by hand.
 *
 * @extends \Halogen\Resource<Redirect>
 */
#[Navigation(icon: Icon::ArrowRightLeft)]
final class RedirectResource extends Resource
{
    use PlacedByPlugin;

    protected string $model = Redirect::class;

    public function __construct(private readonly Redirects $plugin, private readonly Leads $leads) {}

    public function modelLabel(): string
    {
        return __('redirect');
    }

    public function pluralModelLabel(): string
    {
        return __('redirects');
    }

    public function navigationLabel(): string
    {
        return __('Redirects');
    }

    public function recordTitle(Columns $redirect): Column
    {
        return $redirect->from_path;
    }

    public function pageHeading(Page $page): ?PageHeading
    {
        return $page === Page::Index && ! AnswerOldLinks::isInstalled(request())
            ? new PageHeading(subheading: __("The website doesn't answer with these redirects yet: append AnswerOldLinks to its middleware in bootstrap/app.php."))
            : null;
    }

    public function form(Columns $redirect): Form
    {
        return Form::make([
            TextInput::make($redirect->from_path)
                ->label(__('From'))
                ->prefixIcon(Icon::Link)
                ->placeholder('/an-old-address')
                ->required()
                ->maxLength(Address::LONGEST)
                ->unique()
                // A pasted address is kept as a visitor's is looked up, by its path.
                ->dehydrateStateUsing(fn (mixed $link): mixed => is_string($link) && trim($link) !== '' ? Address::pathOf($link) : $link)
                ->helperText(__('End it in /* for a whole section, as in /blog/*.')),
            RedirectFields::leadsTo($redirect->to_path),
            RedirectFields::status($redirect->status),
        ]);
    }

    public function table(Columns $redirect): Table
    {
        // A path tells case and accents apart, so the addresses are searched and sorted as written.
        return Table::make([
            TextColumn::make($redirect->from_path)->label(__('From'))->searchable()->withoutSearchFolding()->sortable()->sortCollation(Collation::Binary)->copyable(),
            TextColumn::make($redirect->to_path)->label(__('Leads to'))->searchable()->withoutSearchFolding(),
            TextColumn::enum($redirect->status)->label(__('Type'))->badge(),
            TextColumn::make($redirect->hits)->label(__('Visits'))->numeric(0)->sortable(),
            TextColumn::make($redirect->last_hit_at)->label(__('Last visit'))->since()->placeholder(__('None yet'))->sortable(),
            TextColumn::make($redirect->created_at)->label(__('Added'))->since()->sortable()->toggleableHiddenByDefault(),
            TextColumn::loaded('record', self::owners(...))->label(__('Record'))->placeholder(__('Added by hand')),
        ])
            ->tabs([
                Tab::make('all')->label(__('All')),
                Tab::make('renames')->label(__('Kept from renames'))->queryUsing(fn (Builder $redirects) => $redirects->whereNotNull('owner_type')),
                Tab::make('by_hand')->label(__('Added by hand'))->filter($redirect->owner_type, null),
            ])
            ->defaultSort($redirect->created_at, SortDirection::Descending)
            ->searchPlaceholder(__('Search both addresses'))
            ->recordActions([EditAction::make(), DeleteAction::make()])
            ->toolbarActions([ActionGroup::make([DeleteBulkAction::make()])])
            ->emptyStateHeading(__('No redirects'))
            ->emptyStateDescription(__('A renamed record keeps its old address here.'))
            ->emptyStateIcon(Icon::ArrowRightLeft);
    }

    public function indexHeaderActions(): array
    {
        return [CheckLink::class];
    }

    public function mutateBeforeCreate(array $attributes): array
    {
        return $this->checked($attributes, null);
    }

    public function mutateBeforeSave(Model $record, array $attributes): array
    {
        return $this->checked($attributes, $record);
    }

    public function afterCreate(Model $record): void
    {
        $record->settle();
    }

    public function afterSave(Model $record): void
    {
        $record->settle();
    }

    public function ai(Columns $redirect): AiAccess
    {
        return AiAccess::read()->description("The website's old addresses and where each leads.")->create()->update()->delete();
    }

    /**
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    private function checked(array $attributes, ?Redirect $redirect): array
    {
        // A write over the API may leave a field out.
        [$from, $to] = [$attributes['from_path'] ?? $redirect?->from_path, $attributes['to_path'] ?? $redirect?->to_path];
        if (is_string($from) && is_string($to)) {
            $this->leads->check($redirect?->id, $from, $to);
        }

        return $attributes;
    }

    /**
     * The title of the record that kept each, or its kind and key for a user who may not view it.
     *
     * @param  Collection<int, Redirect>  $redirects
     * @return array<int, string>
     */
    private static function owners(Collection $redirects): array
    {
        $owners = [];
        foreach ($redirects->whereNotNull('owner_type')->groupBy('owner_type') as $kind => $kept) {
            $links = app(RecordLinks::class)->of((string) $kind, array_values(array_unique(array_map(strval(...), $kept->pluck('owner_id')->all()))));
            foreach ($kept as $redirect) {
                $owners[$redirect->id] = $links[(string) $redirect->owner_id]->title ?? class_basename((string) $kind)." {$redirect->owner_id}";
            }
        }

        return $owners;
    }
}
