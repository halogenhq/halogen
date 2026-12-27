<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Finder;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<User> */
final class PersonResource extends Resource
{
    protected string $model = User::class;

    public function slug(): string
    {
        return 'people';
    }

    public function isSimple(): bool
    {
        return true;
    }

    public function globalSearch(Columns $user): GlobalSearch
    {
        return GlobalSearch::make([$user->name])->withoutSplitTerms()->rankResults()->queryUsing(fn (Builder $query): Builder => $query->orderByDesc('name'));
    }

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([TextColumn::make($user->name)->searchable()])->tabs([Tab::make('writers')->filter($user->role, 'writer'), Tab::make('all')]);
    }
}
