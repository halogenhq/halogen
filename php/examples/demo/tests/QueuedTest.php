<?php

declare(strict_types=1);

use App\Admin\Actions\EmailSelectedSubscribers;
use App\Admin\Actions\RemindPendingReaders;
use App\Admin\Actions\UnsubscribeSelected;
use App\Admin\SubscriberResource;
use App\Enums\IssueStatus;
use App\Enums\Role;
use App\Enums\SubscriberStatus;
use App\Jobs\SendIssueEmail;
use App\Mail\MessageToReaders;
use App\Models\Issue;
use App\Models\Publication;
use App\Models\Subscriber;
use App\Models\User;
use App\Notifications\ConfirmSubscription;
use App\Notifications\IssueEmail;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Queue;
use Illuminate\Support\Testing\Fakes\PendingBatchFake;
use Tests\TestCase;

use function Pest\Laravel\postJson;

/** @return array<string, mixed> */
function lastTold(User $user): array
{
    /** @var array<string, mixed> */
    return $user->notifications()->latest('id')->firstOrFail()->data;
}

function magazine(): Publication
{
    return Publication::query()->where('slug', 'forge')->firstOrFail();
}

it('unsubscribes a whole list, and says who was left', function () {
    $moderator = actAs(Role::Moderator);
    $readers = Subscriber::query()->whereBelongsTo(magazine())->limit(3)->get();
    $readers[0]->forceFill(['status' => SubscriberStatus::Unsubscribed])->save();
    $readers[1]->forceFill(['status' => SubscriberStatus::Subscribed])->save();
    $readers[2]->forceFill(['status' => SubscriberStatus::Bounced])->save();
    postJson('/admin/forge/subscribers/bulk-actions/unsubscribe-selected', ['keys' => $readers->map(fn (Subscriber $reader): string => (string) $reader->id)->all()])->assertRedirect();

    expect($readers->fresh()->pluck('status')->unique()->all())->toBe([SubscriberStatus::Unsubscribed])
        ->and(lastTold($moderator)['title'])->toBe('Unsubscribe: done for 2, skipped 1.');
});

it('queues each run on its worker', function () {
    Bus::fake();
    actAs(Role::Moderator);
    postJson('/admin/forge/subscribers/bulk-actions/unsubscribe-selected', ['all' => true])->assertRedirect();
    postJson('/admin/forge/subscribers/actions/remind-pending-readers')->assertRedirect();
    postJson('/admin/forge/subscribers/bulk-actions/email-selected-subscribers', ['all' => true, 'input' => ['subject' => 'Hi', 'message' => 'Hello']])->assertRedirect();
    TestCase::assertActionQueued(SubscriberResource::class, UnsubscribeSelected::class);
    TestCase::assertActionQueued(SubscriberResource::class, EmailSelectedSubscribers::class, 1);
    TestCase::assertActionQueued(SubscriberResource::class, RemindPendingReaders::class, 1);
    Bus::assertBatched(fn (PendingBatchFake $batch): bool => $batch->queue() === 'mail');
});

it('reminds the readers of the title who never confirmed', function () {
    Notification::fake();
    $moderator = actAs(Role::Moderator);
    $pending = Subscriber::query()->whereBelongsTo(magazine())->where('status', SubscriberStatus::Pending)->count();
    postJson('/admin/forge/subscribers/actions/remind-pending-readers')->assertRedirect();
    Notification::assertSentTimes(ConfirmSubscription::class, $pending);
    expect($pending)->toBeGreaterThan(1)->and($moderator->exists)->toBeTrue();
});

it('writes to the selected readers in one email, which shows none the others', function () {
    Mail::fake();
    $moderator = actAs(Role::Moderator);
    $readers = Subscriber::query()->whereBelongsTo(magazine())->limit(2)->get();
    postJson('/admin/forge/subscribers/bulk-actions/email-selected-subscribers', [
        'keys' => $readers->map(fn (Subscriber $reader): string => (string) $reader->id)->all(),
        'input' => ['subject' => 'Next issue', 'message' => "It arrives on <Friday>.\nSee you."],
    ])->assertRedirect();

    Mail::assertQueued(MessageToReaders::class, function (MessageToReaders $email) use ($moderator, $readers): bool {
        $email->assertHasSubject('Next issue')->assertSeeInHtml('&lt;Friday&gt;', false);

        return $email->hasTo($moderator->email) && count($email->to) === 1 && $readers->every(fn (Subscriber $reader): bool => $email->hasBcc($reader->email));
    });
    expect(lastTold($moderator)['title'])->toBe('Emailed 2 readers.');
});

it('sends an issue once, to the subscribed readers of its title', function () {
    Notification::fake();
    $editor = actAs(Role::Editor);
    $issue = Issue::query()->whereBelongsTo(magazine())->where('status', IssueStatus::Draft)->firstOrFail();
    Subscriber::query()->whereBelongsTo(magazine())->whereNotIn('id', Subscriber::query()->whereBelongsTo(magazine())->limit(3)->pluck('id'))->delete();
    Subscriber::query()->whereBelongsTo(magazine())->update(['status' => SubscriberStatus::Subscribed]);
    Subscriber::query()->whereBelongsTo(magazine())->firstOrFail()->forceFill(['status' => SubscriberStatus::Pending])->save();
    postJson("/admin/forge/issues/{$issue->id}/actions/send-issue")->assertRedirect();

    TestCase::assertDatabaseNotificationSent($editor, 'Sent to 2 readers.');
    expect($issue->refresh()->only('status', 'readers', 'reached'))->toBe(['status' => IssueStatus::Sent, 'readers' => 2, 'reached' => 2]);
    Notification::assertSentTimes(IssueEmail::class, 2);
    $reader = Subscriber::query()->whereBelongsTo(magazine())->where('status', SubscriberStatus::Subscribed)->firstOrFail();
    Notification::assertSentTo($reader, IssueEmail::class, fn (IssueEmail $email): bool => ($email->toMail($reader)->introLines[0] ?? null) === "Hi {$reader->first_name},");
    postJson("/admin/forge/issues/{$issue->id}/actions/send-issue")->assertForbidden();

    actAs(Role::Author);
    $scheduled = Issue::query()->where('status', IssueStatus::Scheduled)->firstOrFail();
    postJson("/admin/forge/issues/{$scheduled->id}/actions/send-issue")->assertForbidden();
});

it('mails no reader an issue that isn\'t sent', function () {
    Notification::fake();
    $job = (new SendIssueEmail(Issue::query()->where('status', IssueStatus::Draft)->firstOrFail()->id, Subscriber::query()->firstOrFail()->id))->withFakeQueueInteractions();
    $job->handle();
    $job->assertFailed();
    Notification::assertNothingSent();
});

it('queues a job for each reader', function () {
    Queue::fake([SendIssueEmail::class]);
    actAs(Role::Editor);
    $issue = Issue::query()->whereBelongsTo(magazine())->where('status', IssueStatus::Draft)->firstOrFail();
    postJson("/admin/forge/issues/{$issue->id}/actions/send-issue")->assertRedirect();
    Queue::assertPushed(SendIssueEmail::class, $issue->refresh()->readers);
});
