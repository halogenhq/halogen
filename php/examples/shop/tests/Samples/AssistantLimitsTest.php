<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/assistant-limits
use App\Enums\Role;
use App\Models\User;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\Reply;
use Tests\TestCase;

it('holds back the eleventh message in a minute', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $this->fakeAssistant(...array_fill(0, 10, Reply::text('Noted.')));
    $assistant = $this->panel()->assistant();
    foreach (range(1, 10) as $message) {
        $assistant->send("Note {$message}")->assertStatus(MessageStatus::Completed);
    }

    $assistant->request('POST', body: ['text' => 'And this'])->assertTooManyRequests()->assertHeader('Retry-After');
});

it('fails the answer where the provider is down', function () {
    /** @var TestCase $this */
    $this->actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $this->fakeAssistant(Reply::failure(503));

    $this->panel()->assistant()->send('Which orders wait to ship?')->assertStatus(MessageStatus::Failed);
});
// #endregion test-and-deploy/test-extensions/assistant-limits

beforeEach(fn () => servesAssistant());
