<?php

declare(strict_types=1);

use GuzzleHttp\Promise\Create;
use GuzzleHttp\Psr7\PumpStream;
use GuzzleHttp\Psr7\Response as HttpResponse;
use Halogen\Ai\Tools\Tool;
use Halogen\Assistant\AnswerStatus;
use Halogen\Assistant\Conversation;
use Halogen\Assistant\ConversationMessage;
use Halogen\Assistant\Run;
use Halogen\Events\AiToolCalled;
use Halogen\Events\AiToolOutcome;
use Halogen\Events\AuthorizationDenied;
use Halogen\Schema\MessageStatus;
use Halogen\Testing\AssistantAnswer;
use Halogen\Testing\AssistantTester;
use Halogen\Testing\Reply;
use Halogen\Tests\ConversationTestCase;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Wire\AidePanelProvider;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\WireTestCase;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\freezeTime;
use function Pest\Laravel\travel;

uses(ConversationTestCase::class);

/** @return list<Reply> */
function renaming(Desk $desk): array
{
    $article = ['resource' => 'articles', 'key' => (string) $desk->article->id];

    return [Reply::call('get-record', $article), Reply::call('update-record', fn (array $read): array => [...$article, 'values' => ['title' => 'Owning'], 'version' => $read['version']])];
}

function askedOverHttp(): void
{
    config(['ai.providers.desk' => ['driver' => 'openai-compatible', 'url' => 'https://ai.test/v1', 'models' => ['text' => ['default' => 'model']]]]);
    AidePanelProvider::$assistant?->provider('desk');
}

it('tells the model what every implementation tells it, by the tools of the step', function () {
    foreach (assistantCases('instructions') as $case) {
        expect(Run::own(array_any($case->tools, fn (string $name): bool => Tool::tryFrom($name)?->writes() === true)))->toBe($case->instructions);
    }
});

it('answers with a stream that its row keeps', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $fake = $this->fakeAssistant(Reply::call('list-records', ['resource' => 'articles']), Reply::text('One article: Borrowing.'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $answer = $chat->send("  Which articles\nare there?  ")->assertStatus(MessageStatus::Completed)->assertToolCalled('list-records')->assertText('Borrowing')->assertNothingProposed();

    expect(array_column($answer->chunks, 'type'))->toBe(['start', 'start-step', 'tool-input-available', 'tool-output-available', 'finish-step', 'start-step', 'text-start', 'text-delta', 'text-end', 'finish-step', 'finish'])
        ->and($answer->chunks[2]['toolCallId'])->toBe('call-1-0')
        ->and($answer->chunks[3]['output'])->toMatchArray(['summary' => 'Read 1 article']);
    $answer->response->assertHeader('x-vercel-ai-ui-message-stream', 'v1');
    $fake->assertSteps(2)->assertPrompted(assistantCases('instructions')[0]->instructions)->assertPrompted('- `articles`: articles. What an issue prints.')->assertPrompted('Borrowing')->assertNotPrompted('Lending')->assertNotPrompted('`tags`');
    $chat->show()->assertOk()
        ->assertJsonPath('conversation.title', 'Which articles are there?')
        ->assertJsonMissingPath('conversation.status')
        ->assertJsonPath('messages.0.parts.0.text', "Which articles\nare there?")
        ->assertJsonPath('messages.1.metadata.status', 'completed')
        ->assertJsonPath('messages.1.parts.1.toolName', 'list-records');
    $chat->request('GET', "/{$chat->conversation()}/calls/call-1-0")->assertOk()->assertJsonPath('input.resource', 'articles')->assertJsonPath('result.records.0.title', 'Borrowing');
    $chat->request('GET', "/{$chat->conversation()}/calls/call-1-7")->assertNotFound();
    $chat->request('GET', "/{$chat->conversation()}/run")->assertNoContent();
});

it('keeps the conversation encrypted', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $this->fakeAssistant(Reply::text('It is quiet.'));
    $this->panel('aide', $desk->forge)->assistant()->send('How is the desk?');

    $rows = (string) json_encode([DB::table('halogen_conversations')->get(), DB::table('halogen_conversation_messages')->get()]);
    expect(str_contains($rows, 'desk') || str_contains($rows, 'quiet'))->toBeFalse();
});

it('asks before each write, and runs the call that the user approved', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $fake = $this->fakeAssistant(...renaming($desk));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $asked = $chat->send('Rename it')->assertStatus(MessageStatus::AwaitingApproval)->assertProposed('update-record', ['Borrowing']);

    expect($desk->article->refresh()->title)->toBe('Borrowing')
        ->and(data_get($asked->called('tool-approval-request', 'update-record'), '0.approvalDescriptor.changes'))->toHaveCount(1);
    $chat->show()->assertJsonPath('conversation.status', 'awaitingApproval');
    $fake->script(Reply::text('Renamed.'));
    $chat->approve($asked)->assertStatus(MessageStatus::Completed)->assertToolCalled('update-record')->assertText('Renamed.');
    expect($desk->article->refresh()->title)->toBe('Owning');
    $chat->approve($asked)->assertHttpStatus(409);
    expect(DB::table('halogen_activity_log')->where('event', 'updated')->value('origin'))->toContain('assistant')->toContain((string) $chat->conversation());
});

it('runs nothing that the user declined or sent another message over', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $delete = Reply::call('delete-record', ['resource' => 'articles', 'key' => (string) $desk->article->id]);
    $fake = $this->fakeAssistant($delete, Reply::text('I left it.'), $delete, Reply::text('Fine.'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $chat->decline($chat->send('Delete it'), 'Not that one')->assertStatus(MessageStatus::Completed)->assertText('I left it.');
    $fake->assertPrompted('Not that one');

    $asked = $chat->send('Delete it then')->assertProposed('delete-record', ['Borrowing']);
    $chat->send('Never mind')->assertText('Fine.');
    $fake->assertPrompted('The user sent a message instead of approving this call, so nothing ran.');
    $chat->approve($asked)->assertHttpStatus(409);
    expect($desk->article->fresh())->not->toBeNull();
    $chat->show()->assertJsonPath('messages.3.metadata.status', 'completed')->assertJsonPath('messages.3.parts.1.state', 'output-denied');
});

it('takes no approval but one to each proposal that waits, with nothing beside it', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $this->fakeAssistant(Reply::call('delete-record', ['resource' => 'articles', 'key' => (string) $desk->article->id])->andCall('create-record', ['resource' => 'articles', 'values' => ['title' => 'New', 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id]]));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    [$delete, $create] = $chat->send('Swap them')->assertProposed('delete-record')->assertProposed('create-record')->waiting();
    $answers = fn (array $answers, array $beside = []) => $chat->request('POST', "/{$chat->conversation()}/approvals", ['answers' => $answers, ...$beside]);
    $yes = fn (string $id): array => ['id' => $id, 'approved' => true];

    $answers([])->assertUnprocessable()->assertJsonStructure(['errors' => ['answers']]);
    $answers([$yes($delete)])->assertUnprocessable()->assertJsonStructure(['errors' => ['answers']]);
    $answers([$yes($delete), $yes($delete)])->assertUnprocessable()->assertJsonStructure(['errors' => ['answers']]);
    $answers([$yes($delete), $yes('01KCV8Y4A2B3C4D5E6F7G8H9JK')])->assertNotFound();
    $answers([[...$yes($delete), 'arguments' => ['key' => 9]], $yes($create)])->assertUnprocessable()->assertJsonStructure(['errors' => ['body']]);
    $answers([$yes($delete), $yes($create)], ['keys' => [1]])->assertUnprocessable()->assertJsonStructure(['errors' => ['body']]);
    $chat->show()->assertJsonPath('conversation.status', 'awaitingApproval');
    expect(Article::query()->count())->toBe(2);
});

it('asks the policy again once the user approved, and lets a proposal lapse', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    Event::fake([AiToolCalled::class, AuthorizationDenied::class]);
    actingAs($desk->ada);
    $this->fakeAssistant(...[...renaming($desk), Reply::text('You may not.'), ...renaming($desk), Reply::text('Too late.')]);
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $asked = $chat->send('Rename it');
    $desk->ada->update(['role' => 'proofreader']);
    $chat->approve($asked)->assertToolError('update-record', '')->assertText('You may not.');
    Event::assertDispatched(AuthorizationDenied::class, fn (AuthorizationDenied $denied): bool => $denied->path === "aide/assistant/conversations/{$chat->conversation()}");
    /** @var list<AiToolCalled> $calls */
    $calls = Event::dispatched(AiToolCalled::class, fn (AiToolCalled $called): bool => $called->tool === 'update-record' && $called->origin?->conversation === $chat->conversation())->flatten()->all();
    expect(array_map(fn (AiToolCalled $called): AiToolOutcome => $called->outcome, $calls))->toBe([AiToolOutcome::Proposed, AiToolOutcome::Refused]);

    $desk->ada->update(['role' => 'editor']);
    $asked = $chat->send('Again');
    travel(61)->minutes();
    $chat->approve($asked)->assertToolError('update-record', 'request expired');
    expect($desk->article->refresh()->title)->toBe('Borrowing');
});

it('reads another user\'s and another tenant\'s conversation as none', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $this->fakeAssistant(Reply::text('Hello.'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $id = (string) $chat->send('Hello')->conversation();
    $refuses = function (AssistantTester $chat) use ($id): void {
        $chat->in($id);
        $chat->show()->assertNotFound();
        $chat->stop()->assertNotFound();
        $chat->follow()->assertHttpStatus(404);
        $chat->send('And me?')->assertHttpStatus(404);
        $chat->request('PATCH', "/{$id}", ['title' => 'Mine'])->assertNotFound();
        $chat->request('DELETE', "/{$id}")->assertNotFound();
        $chat->request('GET', "/{$id}/calls/call-1-0")->assertNotFound();
        $chat->request('POST', "/{$id}/approvals", ['answers' => [['id' => 'x', 'approved' => true]]])->assertNotFound();
        $chat->request('GET')->assertOk()->assertExactJson(['data' => []]);
        $chat->request('GET', "?cursor={$id}")->assertOk()->assertExactJson(['data' => []]);
    };

    $refuses($this->panel('aide', $desk->anvil)->assistant());
    Session::flush();
    actingAs(WireTestCase::editor('editor', $desk->forge));
    $refuses($this->panel('aide', $desk->forge)->assistant());
    expect(Conversation::query()->sole()->title)->toBe('Hello');
});

it('stops where the user asks, and keeps what was written', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $stop = fn () => $chat->in(Conversation::query()->sole()->id)->stop()->assertNoContent();
    $this->fakeAssistant(Reply::text('Half of an')->during($stop)->andCall('list-records', ['resource' => 'articles']), Reply::text('Whole.'));

    $chat->send('Tell me')->assertStatus(MessageStatus::Stopped)->assertText('Half of an');
    $chat->show()->assertJsonMissingPath('conversation.status')->assertJsonPath('messages.1.metadata.status', 'stopped')->assertJsonPath('messages.1.parts.1.text', 'Half of an');
    $chat->send('Go on')->assertText('Whole.');
});

it('runs one answer of a conversation at a time, which another page follows', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $this->fakeAssistant(Reply::text('First.')->during(function () use ($chat): void {
        $chat->in(Conversation::query()->sole()->id)->send('Second')->assertHttpStatus(409);
        $chat->show()->assertJsonPath('conversation.status', 'running');
    }));
    $chat->send('First')->assertStatus(MessageStatus::Completed);

    $answer = ConversationMessage::query()->where('role', 'assistant')->sole();
    $answer->update(['status' => 'running']);
    Conversation::query()->update(['running_message_id' => $answer->id]);
    travel(31)->seconds();
    $chat->follow()->assertHttpStatus(204);
    $chat->show()->assertJsonPath('messages.1.metadata.status', 'interrupted');
});

it('tells the user nothing of a provider that failed but that it did', function (int $status, string $told) {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $this->fakeAssistant(Reply::failure($status));

    $answer = $this->panel('aide', $desk->forge)->assistant()->send('Hello')->assertFailed($told);
    expect(array_column($answer->chunks, 'type'))->toBe(['start', 'message-metadata', 'error', 'finish']);
})->with([
    [500, 'The assistant isn\'t available right now. Try again in a moment.'],
    [413, 'Too much for one request. Ask about fewer records, or start a new conversation.'],
]);

it('answers a call that no tool takes, and one past the most of a step', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $many = Reply::call('drop-tables');
    foreach (range(1, 8) as $_) {
        $many = $many->andCall('list-records', ['resource' => 'issues']);
    }
    $fake = $this->fakeAssistant($many, Reply::text('Done'));
    $answer = $this->panel('aide', $desk->forge)->assistant()->send('Go')->assertToolError('drop-tables', 'No tool')->assertText('Done');

    expect($answer->called('tool-output-available', 'list-records'))->toHaveCount(7);
    $fake->assertPrompted('A step makes 8 calls at most');
});

it('has nothing for who may not open it', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    $url = $this->panel('aide', $desk->forge)->assistant();
    $url->request('GET')->assertUnauthorized();
    actingAs($desk->ada);
    $url->request('GET')->assertNotFound();
    expect($this->panel('aide', $desk->forge)->get('articles')->prop('panel'))->not->toHaveProperty('assistant');
    $this->fakeAssistant();
    expect($this->panel('aide', $desk->forge)->get('articles')->prop('panel.assistant.conversationsUrl'))->toBe('/aide/forge/assistant/conversations');
    $url->send('   ')->assertHttpStatus(422)->response->assertJsonStructure(['errors' => ['text']]);
    $url->send(str_repeat('a', 10_001))->assertHttpStatus(422)->response->assertJsonStructure(['errors' => ['text']]);
    $url->request('POST', '', ['text' => 'Hi', 'role' => 'system'])->assertUnprocessable()->assertJsonStructure(['errors' => ['body']]);
    $url->share(['type' => 'record', 'resource' => 'articles', 'key' => 1, 'values' => []])->send('Hi')->assertHttpStatus(422)->response->assertJsonStructure(['errors' => ['body']]);
});

it('refuses an approval that another came before, whatever waits by then', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $create = fn (string $title): Reply => Reply::call('create-record', ['resource' => 'articles', 'values' => ['title' => $title, 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id]]);
    $fake = $this->fakeAssistant($create('Once'), $create('Next'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $asked = $chat->send('Add it');
    // The other request answers once this one has read what waits.
    $first = null;
    DB::listen(function (QueryExecuted $query) use (&$first, $chat, $asked): void {
        if ($first === null && str_starts_with($query->sql, 'select') && str_contains($query->sql, 'halogen_conversation_messages')) {
            $first = false;
            $first = $chat->approve($asked);
        }
    });

    $second = $chat->approve($asked)->assertHttpStatus(409);
    expect($first)->toBeInstanceOf(AssistantAnswer::class)->and($first?->waiting())->toHaveCount(1)
        ->and($second->waiting())->toBe([])
        ->and(Article::query()->where('title', 'Once')->count())->toBe(1);
    $fake->assertSteps(2);
});

it('declines what waits when the message comes, and nothing that came to wait since', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $list = Reply::call('delete-record', ['resource' => 'articles', 'key' => (string) $desk->article->id]);
    $this->fakeAssistant($list);
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $chat->send('Delete it');
    $changed = false;
    DB::listen(function (QueryExecuted $query) use (&$changed): void {
        if (! $changed && str_starts_with($query->sql, 'select') && str_contains($query->sql, 'halogen_conversation_messages')) {
            $changed = true;
            $answer = ConversationMessage::query()->where('role', 'assistant')->sole();
            $answer->update(['steps' => [...$answer->steps, 'calls' => 2]]);
        }
    });

    $chat->send('Never mind')->assertHttpStatus(409);
    $chat->show()->assertJsonPath('conversation.status', 'awaitingApproval');
});

it('writes a row that nothing changed since its last write', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $this->fakeAssistant(Reply::text('One.'));
    freezeTime();
    $this->panel('aide', $desk->forge)->assistant()->send('One');
    $answer = ConversationMessage::query()->where('role', 'assistant')->sole();

    expect($answer->writeWhile(AnswerStatus::Completed, ['steps' => $answer->steps]))->toBeTrue()
        ->and($answer->writeWhile(AnswerStatus::Running, ['steps' => $answer->steps]))->toBeFalse();
});

it('says that it goes on while a provider takes long to begin', function () {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    askedOverHttp();
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $seen = null;
    Http::fake(function () use ($chat, &$seen) {
        travel(40)->seconds();
        $seen = $chat->in(Conversation::query()->sole()->id)->show()->json('messages.1.metadata.status');

        return Http::response("data: {\"choices\":[{\"delta\":{\"content\":\"Here.\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n", 200, ['Content-Type' => 'text/event-stream']);
    });

    $chat->send('Go')->assertText('Here.')->assertStatus(MessageStatus::Completed);
    expect($seen)->toBe('running');
});

it('ends an answer that streams for more than five minutes', function (string $delta) {
    /** @var ConversationTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    askedOverHttp();
    $minutes = 0;
    $body = new PumpStream(function () use (&$minutes, $delta): ?string {
        travel(1)->minutes();

        // Each read takes 8 KB.
        return ++$minutes > 10 ? null : ': '.str_repeat('a', 8192)."\ndata: {\"choices\":[{\"delta\":{$delta}}]}\n\n";
    });
    Http::fake(fn () => Create::promiseFor(new HttpResponse(200, ['Content-Type' => 'text/event-stream'], $body)));

    $this->panel('aide', $desk->forge)->assistant()->send('Go')->assertFailed('The answer stopped after 5 minutes. Ask again to continue.');
    expect($minutes)->toBeLessThan(8);
})->with([
    'words' => '{"content":"And on. "}',
    'the arguments of a call' => '{"tool_calls":[{"index":0,"id":"x","function":{"name":"list-records","arguments":" "}}]}',
]);
