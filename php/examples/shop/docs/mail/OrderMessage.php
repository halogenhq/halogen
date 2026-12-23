<?php

declare(strict_types=1);

namespace App\Mail;

use App\Models\Order;
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;
use Illuminate\Support\Str;

final class OrderMessage extends Mailable
{
    use Queueable;
    use SerializesModels;

    public function __construct(private readonly Order $order, private readonly string $text) {}

    public function envelope(): Envelope
    {
        return new Envelope(subject: "Your order #{$this->order->number}");
    }

    // #region forms/rich-editor/16
    public function content(): Content
    {
        $message = RichContentRenderer::make()
            ->mergeTagsUsing(fn (string $tag): ?string => match ($tag) {
                'first_name' => Str::before((string) $this->order->customer?->name, ' '),
                'order_number' => $this->order->number,
                default => null,
            })
            ->toHtml($this->text);

        return new Content(htmlString: (string) $message);
    }
    // #endregion forms/rich-editor/16
}
