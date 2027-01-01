<?php

declare(strict_types=1);

namespace App\Mail;

use App\Models\Publication;
use App\Models\Subscriber;
use Halogen\EmailTexts\DefaultText;
use Halogen\EmailTexts\EmailText;
use Halogen\EmailTexts\HasEmailText;
use Halogen\EmailTexts\InteractsWithEmailText;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Mail\Mailable;
use Illuminate\Queue\SerializesModels;
use Illuminate\Support\Facades\URL;

/** The link that confirms a pending reader's address, in the words that the community team gives it for each title. */
final class ConfirmSubscription extends Mailable implements HasEmailText
{
    use InteractsWithEmailText, Queueable, SerializesModels;

    public function __construct(private readonly string $firstName, private readonly Publication $publication, private readonly string $link) {}

    public static function for(Subscriber $reader): self
    {
        return new self($reader->first_name, $reader->publication()->firstOrFail(), URL::signedRoute('subscriptions.confirm', $reader));
    }

    public static function emailText(EmailText $text): EmailText
    {
        return $text->name('confirm-subscription')
            ->label(__('Confirmation email'))
            ->description(__('It asks a reader to confirm their address'))
            ->tags(['first_name' => __('First name'), 'publication' => __('Publication'), 'confirm_button' => __('Confirm button')])
            ->htmlTags('confirm_button')
            ->requiredTags('confirm_button')
            ->defaultUsing(fn (): DefaultText => new DefaultText(
                __('Confirm your subscription to {{ publication }}'),
                __("<p>Hi {{ first_name }},</p><p>Please confirm that you want the newsletter of {{ publication }} at this address.</p><p>{{ confirm_button }}</p><p>If you didn't sign up for it, ignore this email and you won't get the newsletter.</p>"),
            ));
    }

    public static function sample(): static
    {
        $title = Publication::query()->whereKey(app(CurrentTenant::class)->get()?->getKey())->firstOrFail();

        return new self('Mai', $title, 'https://theforge.example/subscriptions/confirm');
    }

    public function emailTagValue(string $tag): string|Htmlable|null
    {
        return match ($tag) {
            'first_name' => $this->firstName,
            'publication' => $this->publication->name,
            'confirm_button' => EmailText::button(__('Confirm my address'), $this->link),
            default => null,
        };
    }

    public function emailTextTenant(): Publication
    {
        return $this->publication;
    }
}
