<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/placing-actions/3
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;

/** @extends PageAction<NoInput> */
final class ArchiveSoldOut extends PageAction
{
    public function ability(): string
    {
        return 'archiveSoldOut';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Archive sold-out products')
            ->icon(Icon::Archive)
            ->requiresConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        $count = Product::query()
            ->where('status', ProductStatus::Active)
            ->where('stock', 0)
            ->update(['status' => ProductStatus::Archived]);

        return ActionResult::success("Archived {$count} products.");
    }
}
// #endregion actions/placing-actions/3
