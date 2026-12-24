<?php

declare(strict_types=1);

use Halogen\Assistant\AnswerStatus;
use Halogen\Assistant\Conversation;
use Halogen\Assistant\ConversationMessage;
use Halogen\Testing\Reply;
use Halogen\Tests\ConversationTestCase;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Wire\AidePanelProvider;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\Processes;
use Illuminate\Cache\RateLimiter;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

use function Pest\Laravel\actingAs;

uses(ConversationTestCase::class);

beforeEach(function () {
    /** @var ConversationTestCase $this */
    if (! Processes::work()) {
        $this->markTestSkipped('The database takes one connection alone.');
    }
    Schema::dropIfExists('cache');
    Schema::dropIfExists('cache_locks');
    Schema::create('cache', function (Blueprint $table): void {
        $table->string('key')->primary();
        $table->mediumText('value');
        $table->bigInteger('expiration');
    });
    Schema::create('cache_locks', function (Blueprint $table): void {
        $table->string('key')->primary();
        $table->string('owner');
        $table->bigInteger('expiration');
    });
    config(['cache.default' => 'database', 'cache.stores.database' => ['driver' => 'database', 'table' => 'cache', 'lock_table' => 'cache_locks']]);
    app()->forgetInstance(RateLimiter::class);
});

afterEach(function () {
    Schema::dropIfExists('cache');
    Schema::dropIfExists('cache_locks');
    MigratedTables::$paths = [];
});

it('runs what one of many approvals answers, once', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $create = Reply::call('create-record', ['resource' => 'articles', 'values' => ['title' => 'Once', 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id]]);
    $fake = $this->fakeAssistant($create);
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $asked = $chat->send('Add it');
    $fake->script(Reply::text('Added.'));

    $statuses = Processes::run(3, function (int $at, Closure $mark, Closure $await) use ($chat, $asked): int {
        $mark('ready');
        $await('ready', 3);

        return $chat->approve($asked)->response->getStatusCode();
    });

    sort($statuses);
    expect($statuses)->toBe([200, 409, 409])->and(Article::query()->where('title', 'Once')->count())->toBe(1);
});

it('refuses an approval of what was answered in another process, though the next proposal waits', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $create = fn (string $title): Reply => Reply::call('create-record', ['resource' => 'articles', 'values' => ['title' => $title, 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id]]);
    $fake = $this->fakeAssistant($create('Once'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $asked = $chat->send('Add it');
    $fake->script($create('Next'));

    $statuses = Processes::run(2, function (int $at, Closure $mark, Closure $await) use ($chat, $asked): int {
        if ($at === 0) {
            $await('read');
            $status = $chat->approve($asked)->response->getStatusCode();
            $mark('answered');

            return $status;
        }
        $isRead = false;
        DB::listen(function (QueryExecuted $query) use (&$isRead, $mark, $await): void {
            if (! $isRead && str_starts_with($query->sql, 'select') && str_contains($query->sql, 'halogen_conversation_messages')) {
                $isRead = true;
                $mark('read');
                $await('answered');
            }
        });

        return $chat->approve($asked)->response->getStatusCode();
    });

    expect($statuses)->toBe([200, 409])
        ->and(Article::query()->where('title', 'Once')->count())->toBe(1)
        ->and(ConversationMessage::query()->where('status', AnswerStatus::AwaitingApproval)->count())->toBe(1);
});

it('lets through as many messages at once as the user has left', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    AidePanelProvider::$assistant?->rateLimit(2);
    $this->fakeAssistant(Reply::text('One.'));

    $statuses = Processes::run(8, function (int $at, Closure $mark, Closure $await) use ($desk): int {
        $mark('ready');
        $await('ready', 8);

        return $this->panel('aide', $desk->forge)->assistant()->send('Go')->response->getStatusCode();
    });

    expect(array_count_values($statuses))->toEqual([200 => 2, 429 => 6])->and(Conversation::query()->count())->toBe(2);
});

it('runs three answers of a user at once in as many processes', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);

    $statuses = Processes::run(6, function (int $at, Closure $mark, Closure $await) use ($desk): int {
        $this->fakeAssistant(Reply::text('One.')->during(fn () => $await('refused', 3)));
        $mark('ready');
        $await('ready', 6);
        $status = $this->panel('aide', $desk->forge)->assistant()->send('Go')->response->getStatusCode();
        if ($status === 429) {
            $mark('refused');
        }

        return $status;
    });

    expect(array_count_values($statuses))->toEqual([200 => 3, 429 => 3])->and(DB::table('cache_locks')->count())->toBe(0);
});
