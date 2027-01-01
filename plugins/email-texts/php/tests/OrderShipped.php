<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Halogen\EmailTexts\DefaultText;
use Halogen\EmailTexts\EmailText;
use Halogen\EmailTexts\HasEmailText;
use Halogen\EmailTexts\InteractsWithEmailText;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Mail\Mailable;

/** An email of the application, or of a team where it has one. */
final class OrderShipped extends Mailable implements HasEmailText
{
    use InteractsWithEmailText;

    public function __construct(private readonly string $customer = '', private readonly ?Team $team = null) {}

    public static function emailText(EmailText $text): EmailText
    {
        return $text->name('order-shipped')
            ->label('Order shipped')
            ->description('It goes out as the parcel leaves.')
            ->tags(['customer_name' => 'Customer name', 'order_number' => 'Order number', 'track_button' => 'Track button'])
            ->htmlTags('track_button')
            ->requiredTags('track_button')
            ->defaultUsing(fn (): DefaultText => str_starts_with(app()->getLocale(), 'vi')
                ? new DefaultText('Đơn {{ order_number }} đã đi', '<p>{{ track_button }}</p>')
                : new DefaultText('Order {{ order_number }} is on its way', "<p>Hi {{ customer_name }},</p>\n\n<p>{{ track_button }}</p>"));
    }

    public static function sample(): static
    {
        return new self('Sample');
    }

    public function emailTagValue(string $tag): string|Htmlable|null
    {
        return match ($tag) {
            'customer_name' => $this->customer,
            'order_number' => '#7',
            'track_button' => EmailText::button('Track', 'https://example.com/track?a=1&b=2'),
            default => null,
        };
    }

    public function emailTextTenant(): ?Team
    {
        return $this->team;
    }
}
