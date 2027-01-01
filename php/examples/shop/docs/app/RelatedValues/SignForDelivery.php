<?php

declare(strict_types=1);

namespace Docs\RelatedValues;

// #region extending/custom-components/action-upload
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\Upload;
use Illuminate\Support\Facades\Storage;

/** @extends Action<Order, SignInput> */
final class SignForDelivery extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(SignInput::class, fn (Columns $input): array => [
            CustomField::make($input->signature, 'SignatureBox')
                ->uploads(FileRules::make()->image()->maxSize(512))
                ->required(),
        ]);
    }

    public function handle(Order $order, SignInput $input): ActionResult
    {
        $signature = Upload::take($input->signature);
        Storage::disk('local')->putFileAs('signatures', $signature->file(), "{$order->id}.png");

        return ActionResult::success('Delivery signed.');
    }
}
// #endregion extending/custom-components/action-upload
