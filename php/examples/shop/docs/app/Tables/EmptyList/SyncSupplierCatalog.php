<?php

declare(strict_types=1);

namespace Docs\Tables\EmptyList;

// #region tables/layout/empty-state-2
use App\Models\Product;
use App\Services\SupplierCatalog;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Product, NoInput> */
final class SyncSupplierCatalog extends ResourceAction
{
    protected string $model = Product::class;

    public function __construct(private readonly SupplierCatalog $catalog) {}

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Sync supplier catalog')->icon(Icon::RefreshCw);
    }

    public function handle(Input $input): ActionResult
    {
        $synced = $this->catalog->sync();

        return ActionResult::success("{$synced} products synced as drafts.");
    }
}
// #endregion tables/layout/empty-state-2
