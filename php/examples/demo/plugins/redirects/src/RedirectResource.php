<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Collation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Redirect> */
final class RedirectResource extends Resource
{
    protected string $model = Redirect::class;

    public function __construct(private readonly Redirects $plugin) {}

    public function recordTitle(Columns $redirect): Column
    {
        return $redirect->from_path;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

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

    public function navigationIcon(): Icon
    {
        return Icon::ArrowRightLeft;
    }

    public function navigationSort(): int
    {
        return 2;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function form(Columns $redirect): Form
    {
        return Form::make([
            // Kept as Check a link reads one, so that a link finds it with its host, its query string or a trailing slash.
            TextInput::make($redirect->from_path)
                ->label(__('Old link'))
                ->prefixIcon(Icon::Link)
                ->placeholder(__('/read/forge/an-old-headline'))
                ->required()
                ->maxLength(512)
                ->unique()
                ->dehydrateStateUsing(fn (mixed $link): mixed => is_string($link) && trim($link) !== '' ? Redirect::pathOf($link) : $link),
            TextInput::make($redirect->to_path)
                ->label(__('Leads to'))
                ->placeholder(__('/read/forge/the-new-headline'))
                ->required()
                ->maxLength(512)
                ->startsWith('/')
                // A browser reads these as another website's address.
                ->doesntStartWith('//', '/\\'),
            Select::enum($redirect->status)
                ->label(__('Redirect status'))
                ->required()
                ->default(Status::MovedPermanently)
                ->helperText(__('301 unless the old link comes back')),
        ]);
    }

    public function table(Columns $redirect): Table
    {
        return Table::make([
            TextColumn::make($redirect->from_path)->label(__('Old link'))->searchable()->withoutSearchFolding()->sortable()->sortCollation(Collation::Binary)->copyable(),
            TextColumn::make($redirect->to_path)->label(__('Leads to'))->searchable()->withoutSearchFolding(),
            TextColumn::make($redirect->status)->label(__('Redirect status'))->badge(),
            TextColumn::make($redirect->created_at)->label(__('Kept'))->since()->sortable(),
        ])->defaultSort($redirect->created_at, SortDirection::Descending);
    }
}
