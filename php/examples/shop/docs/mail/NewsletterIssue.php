<?php

declare(strict_types=1);

namespace App\Mail;

use App\Models\Customer;
use Halogen\RichContent\MergeTags;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Support\Str;

final class NewsletterIssue extends Mailable
{
    public function __construct(private readonly Customer $customer, private readonly string $text) {}

    // #region forms/text-input/fill-merge-tags
    public function envelope(): Envelope
    {
        return new Envelope(subject: MergeTags::fill($this->text, fn (string $tag): ?string => match ($tag) {
            'first_name' => Str::before($this->customer->name, ' '),
            'country' => $this->customer->country,
            default => null,
        }));
    }
    // #endregion forms/text-input/fill-merge-tags
}
