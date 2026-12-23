<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/text-input/22
use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Support\Str;

/** @extends FormAction<Product> */
final class NormalizeSku extends FormAction
{
    protected string $model = Product::class;

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Capitalize')
            ->button()
            ->tooltip('Convert the SKU to uppercase')
            ->requiresConfirmation()
            ->modalHeading('Capitalize the SKU?')
            ->modalDescription('This replaces the letters in the SKU with capitals.')
            ->authorizationTooltip()
            ->rateLimit(Limit::perHour(30));
    }

    public function handle(FormState $state, Columns $product): ?ActionResult
    {
        $state->set($product->sku, Str::upper($state->get($product->sku) ?? ''));

        return null;
    }
}
// #endregion forms/text-input/22
