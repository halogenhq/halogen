<?php

declare(strict_types=1);

namespace Docs\Hooks\Trash;

use Docs\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }

    // #region resources/lifecycle-hooks/restore
    #[\Override]
    public function beforeRestore(Model $product): void
    {
        if (Product::query()->where('name', $product->name)->exists()) {
            throw new ConflictHttpException("Another product is called {$product->name}. Rename it first.");
        }
    }
    // #endregion resources/lifecycle-hooks/restore
}
