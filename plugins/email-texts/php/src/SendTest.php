<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Contracts\Auth\CanResetPassword;
use Illuminate\Mail\Mailable;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Traits\Localizable;
use Throwable;

/**
 * Sends what goes out in a language, over the sample's values and with a mark before its subject.
 *
 * @extends Action<LanguageText, TestInput>
 */
final class SendTest extends Action
{
    use Localizable;

    public function __construct(private readonly EmailTexts $plugin, private readonly Composer $composer) {}

    public function ability(): string
    {
        return 'sendTest';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Send a test'))
            ->pastLabel(__('Sent a test'))
            ->icon(Icon::Send)
            ->schema(TestInput::class, fn (Columns $input): array => [
                TextInput::make($input->address)->label(__('Send to'))->helperText(__('It sends the text that goes out, with made-up values. Unsaved changes aren\'t in it.'))->email()->required(),
            ])
            ->fillUsing(function (): TestInput {
                $user = Auth::user();

                return new TestInput($user instanceof CanResetPassword ? $user->getEmailForPasswordReset() : '');
            })
            ->rateLimit(Limit::perMinute(10));
    }

    /** Sends at once, so that the page says when the mailer refuses it. */
    public function handle(LanguageText $text, TestInput $input): ActionResult
    {
        try {
            $sample = $this->withLocale($text->locale, fn (): Mailable => $text->email::sample());
            $this->composer->during(Purpose::Test, $this->plugin->scopes(), fn () => Mail::to($input->address)->locale($text->locale)->sendNow($sample));
        } catch (Throwable $failure) {
            report($failure);

            return ActionResult::notify(Notification::make(__('The test can\'t be sent.'))->body(__('The application\'s log says why.'))->status(Status::Danger));
        }

        return ActionResult::success(__('The test is on its way to :address.', ['address' => $input->address]));
    }
}
