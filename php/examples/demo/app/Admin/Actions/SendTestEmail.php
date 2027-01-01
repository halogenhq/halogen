<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use App\Notifications\TestEmail;
use App\Settings\PublicationSettings;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Validator;

/**
 * Mails the editor from the contact address as the form holds it, before they save it. Five an hour, so that a mail
 * provider never takes the publication for a spammer.
 *
 * @extends FormAction<PublicationSettings>
 */
final class SendTestEmail extends FormAction
{
    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Send a test email'))
            ->pastLabel(__('Sent a test email'))
            ->icon(Icon::Send)
            ->rateLimit(Limit::perHour(5))
            ->rateLimitedNotificationUsing(fn (int $seconds): Notification => Notification::make(__('Five test emails an hour'))
                ->body(__('Send the next one in :minutes minutes', ['minutes' => (int) ceil($seconds / 60)]))
                ->status(Status::Warning));
    }

    /** @param Columns<PublicationSettings> $columns */
    public function handle(FormState $state, Columns $columns): ActionResult
    {
        $user = Auth::user();
        assert($user instanceof User);
        Validator::validate(
            ['contact_email' => $state->get($columns->contact_email)],
            ['contact_email' => ['required', 'email']],
            attributes: ['contact_email' => __('contact address')],
        );
        $user->notify(new TestEmail((string) $state->get($columns->contact_email), (string) $state->get($columns->site_name)));

        return ActionResult::success(__('Test email sent to :email', ['email' => $user->email]));
    }
}
