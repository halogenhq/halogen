<?php

declare(strict_types=1);

namespace Docs\Authorization\Guests;

// #region users-and-access/authorization/guest-access-1
use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Product> */
final class CatalogResource extends Resource
{
    protected string $model = Product::class;

    public function slug(): string
    {
        return 'catalog';
    }

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return $user instanceof User && $user->isAdmin()
            ? $query
            : $query->where('status', ProductStatus::Active);
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name),
            TextEntry::relationship($product->category->name)->label('Category'),
            TextEntry::make($product->price)->money('USD'),
            TextEntry::make($product->description)->html(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable()->sortable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
        ]);
    }
}
// #endregion users-and-access/authorization/guest-access-1
