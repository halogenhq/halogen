<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Enums\SubscriberStatus;
use App\Mail\ConfirmSubscription;
use App\Models\Publication;
use App\Models\Subscriber;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\URL;

use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\post;

it('mails a new reader the link that confirms their address', function () {
    Mail::fake();
    actAs(Role::Moderator);

    post('/admin/forge/subscribers', ['email' => 'an@example.com', 'first_name' => "An O'Neil"])->assertRedirect('/admin/forge/subscribers');

    $reader = Subscriber::query()->where('email', 'an@example.com')->sole();
    Mail::assertQueued(ConfirmSubscription::class, fn (ConfirmSubscription $email): bool => $email->hasTo($reader->email) && str_contains(html_entity_decode($email->render(), ENT_QUOTES), "Hi An O'Neil,"));

    get("/subscriptions/{$reader->id}/confirm")->assertForbidden();
    get(URL::signedRoute('subscriptions.confirm', $reader))->assertOk();
    expect($reader->refresh()->status)->toBe(SubscriberStatus::Subscribed)->and($reader->confirmed_at)->not->toBeNull();
});

it('mails none whom the team subscribes, or who needs no email', function (array $input) {
    Mail::fake();
    actAs(Role::Moderator);

    post('/admin/forge/subscribers', ['email' => 'an@example.com', 'first_name' => 'An', ...$input])->assertRedirect('/admin/forge/subscribers');

    Mail::assertNothingOutgoing();
})->with([[['send_confirmation' => false]], [['status' => 'subscribed']], [['status' => 'subscribed', 'send_confirmation' => true]]]);

it('writes to each reader in their language, in the words of their title', function () {
    Mail::fake();
    actAs(Role::Moderator);
    $button = '<span data-type="mergeTag" data-id="confirm_button">{{ confirm_button }}</span>';
    patch('/admin/forge/confirm-subscription/vi', ['subject' => 'Chào mừng {{ first_name }}', 'body' => "<p>Một bước nữa thôi.</p><p>{$button}</p>"])->assertRedirect()->assertSessionHasNoErrors();

    $subject = function (string $slug, string $locale): ?string {
        $title = Publication::query()->where('slug', $slug)->firstOrFail();
        $reader = Subscriber::query()->whereBelongsTo($title)->firstOrFail()->forceFill(['first_name' => 'An', 'locale' => $locale]);
        $reader->sendConfirmation();
        $email = Mail::queued(ConfirmSubscription::class)->last();

        return $email?->withLocale($locale, fn (): ?string => $email->envelope()->subject);
    };
    expect($subject('forge', 'vi'))->toBe('Chào mừng An')
        ->and($subject('forge', 'en'))->toBe('Confirm your subscription to The Forge')
        ->and($subject('anvil', 'vi'))->toBe('Xác nhận đăng ký bản tin The Anvil');
});

it('keeps the link in the text that the team writes', function () {
    actAs(Role::Moderator);

    patch('/admin/forge/confirm-subscription/en', ['subject' => 'Welcome', 'body' => '<p>Welcome aboard.</p>'])->assertSessionHasErrors('body');
});

it('sends the team a test of the email', function () {
    Mail::fake();
    actAs(Role::Moderator);

    post('/admin/forge/confirm-subscription/vi/actions/send-test', ['address' => 'team@theforge.example'])->assertRedirect()->assertSessionHasNoErrors();
    Mail::assertSent(ConfirmSubscription::class, fn (ConfirmSubscription $email): bool => $email->hasTo('team@theforge.example'));
});
