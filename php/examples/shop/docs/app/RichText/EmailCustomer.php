<?php

declare(strict_types=1);

namespace Docs\RichText;

// #region forms/rich-editor/13
use App\Mail\OrderMessage;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\RichEditor;
use Halogen\Schema\RichEditorTool;
use Illuminate\Support\Facades\Mail;

/** @extends Action<Order, OrderEmail> */
final class EmailCustomer extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(OrderEmail::class, fn (Columns $email): array => [
            RichEditor::make($email->message)
                ->toolbarButtons([
                    [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                    [RichEditorTool::MergeTags],
                ])
                ->mergeTags(['first_name' => 'First name', 'order_number' => 'Order number']),
        ]);
    }

    public function handle(Order $order, OrderEmail $input): null
    {
        Mail::to($order->customer)->send(new OrderMessage($order, $input->message));

        return null;
    }
}
// #endregion forms/rich-editor/13
