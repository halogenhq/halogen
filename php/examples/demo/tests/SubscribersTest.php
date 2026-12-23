<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Enums\SubscriberStatus;
use App\Mail\ConfirmSubscription;
use App\Models\Subscriber;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\URL;

use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('mails a new reader the link that confirms their address', function () {
    Mail::fake();
    actAs(Role::Moderator);

    post('/admin/forge/subscribers', ['email' => 'an@example.com', 'first_name' => "An O'Neil"])->assertRedirect('/admin/forge/subscribers');

    $reader = Subscriber::query()->where('email', 'an@example.com')->sole();
    Mail::assertQueued(ConfirmSubscription::class, fn (ConfirmSubscription $mail): bool => $mail->hasTo('an@example.com'));
    new ConfirmSubscription($reader)->assertSeeInText("Hi An O'Neil,")->assertSeeInText(URL::signedRoute('subscriptions.confirm', $reader));

    get("/subscriptions/{$reader->id}/confirm")->assertForbidden();
    get(URL::signedRoute('subscriptions.confirm', $reader))->assertOk();
    expect($reader->refresh()->status)->toBe(SubscriberStatus::Subscribed)->and($reader->confirmed_at)->not->toBeNull();
});

it('mails none whom the team subscribes, or who needs no email', function (array $input) {
    Mail::fake();
    actAs(Role::Moderator);

    post('/admin/forge/subscribers', ['email' => 'an@example.com', 'first_name' => 'An', ...$input])->assertRedirect('/admin/forge/subscribers');

    Mail::assertNothingQueued();
})->with([[['send_confirmation' => false]], [['status' => 'subscribed']], [['status' => 'subscribed', 'send_confirmation' => true]]]);
