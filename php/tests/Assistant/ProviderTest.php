<?php

declare(strict_types=1);

use GuzzleHttp\Promise\PromiseInterface;
use GuzzleHttp\Psr7\PumpStream;
use Halogen\Assistant\Model\EventStream;
use Halogen\Assistant\Model\Model;
use Halogen\Assistant\Model\ModelCall;
use Halogen\Assistant\Model\ModelTool;
use Halogen\Assistant\Model\ProviderFailed;
use Halogen\Assistant\Model\StepListener;
use Halogen\Tests\AssistantTestCase;
use Halogen\Tests\Contract\Contract;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Sleep;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Messages\AssistantMessage;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Messages\ToolResultMessage;
use Laravel\Ai\Messages\UserMessage;
use Laravel\Ai\Responses\Data\ToolCall;
use Laravel\Ai\Responses\Data\ToolResult;

uses(AssistantTestCase::class);

class HeardStep implements StepListener
{
    /** @var list<array<string, mixed>> */
    public array $events = [];

    /** @var list<float> */
    public array $waits = [];

    public int $beats = 0;

    public function text(string $delta): void
    {
        $this->events[] = ['type' => 'text_delta', 'delta' => $delta];
    }

    public function used(int $input, int $output): void
    {
        $this->events[] = ['type' => 'usage', 'input_tokens' => $input, 'output_tokens' => $output];
    }

    public function waits(float $seconds): void
    {
        $this->waits[] = $seconds;
    }

    public function beat(int $seconds = 0): void
    {
        $this->beats++;
    }
}

/** @return Closure(): iterable<string, array{string, array<string, mixed>}> */
function providerCases(): Closure
{
    return function (): iterable {
        foreach (['anthropic', 'openai', 'openai-compatible'] as $wire) {
            foreach ((array) glob(Contract::root()."/conformance/assistant/providers/{$wire}/*.json") as $path) {
                /** @var array<string, mixed> $case */
                $case = json_decode((string) file_get_contents((string) $path), true, flags: JSON_THROW_ON_ERROR);
                yield $wire.'/'.basename((string) $path, '.json') => [$wire, $case];
            }
        }
    };
}

/** @param array<string, mixed> $settings */
function providerOfWire(string $wire, array $settings, ?string $model = null): Model
{
    $provider = Ai::build(array_filter([
        'driver' => $wire,
        'key' => $settings['api_key'] ?? null,
        'url' => $settings['base_url'] ?? null,
        'models' => isset($settings['default_model']) ? ['text' => ['default' => $settings['default_model']]] : null,
    ]));
    assert($provider instanceof TextProvider);

    return new Model($provider, $model, app(Dispatcher::class));
}

/**
 * @param  list<array<string, mixed>>  $messages
 * @return list<Message>
 */
function caseMessages(array $messages): array
{
    return array_map(function (array $message): Message {
        /** @var array{role: string, content: list<array{type: string, text?: string, id?: string, name?: string, arguments?: array<string, mixed>, output?: string, failed?: bool, denied?: bool}>, replay_blocks?: list<array<string, mixed>>} $message */
        $parts = new Collection($message['content']);
        $text = $parts->pluck('text')->implode('');

        return match ($message['role']) {
            'user' => new UserMessage($text),
            'assistant' => new AssistantMessage(
                $text,
                $parts->where('type', 'tool_call')->values()->map(fn (array $part): ToolCall => new ToolCall($part['id'] ?? '', $part['name'] ?? '', $part['arguments'] ?? [], $part['id'] ?? '')),
                $message['replay_blocks'] ?? [],
            ),
            default => new ToolResultMessage($parts->map(fn (array $part): ToolResult => new ToolResult($part['id'] ?? '', $part['name'] ?? '', [], $part['output'] ?? '', $part['id'] ?? '', failed: $part['failed'] ?? false))),
        };
    }, $messages);
}

/** @param array<string, mixed> $answer */
function caseAnswer(array $answer): PromiseInterface
{
    /** @var array{status: int, headers?: array<string, string>, body?: array<string, mixed>, events?: list<array{event?: string, data: mixed, padding?: int}>} $answer */
    if (! isset($answer['events'])) {
        return Http::response($answer['body'] ?? [], $answer['status'], $answer['headers'] ?? []);
    }
    $body = '';
    foreach ($answer['events'] as $event) {
        $data = is_string($event['data']) ? $event['data'] : json_encode($event['data'], JSON_THROW_ON_ERROR);
        $body .= (isset($event['event']) ? "event: {$event['event']}\n" : '')."data: {$data}".str_repeat(' ', $event['padding'] ?? 0)."\n\n";
    }

    return Http::response($body, $answer['status'], ['Content-Type' => 'text/event-stream']);
}

/**
 * The request without what the SDK writes in its own way, to the same effect.
 *
 * @param  array<array-key, mixed>  $body
 * @return array<array-key, mixed>
 */
function asCases(array $body): array
{
    if (in_array($body['tool_choice'] ?? null, ['auto', ['type' => 'auto']], true)) {
        unset($body['tool_choice']);
    }
    if (($body['include'] ?? null) === ['reasoning.encrypted_content']) {
        unset($body['include']);
    }
    if (is_array($body['tools'] ?? null)) {
        $body['tools'] = array_map(fn (mixed $tool): mixed => is_array($tool) ? array_diff_key($tool, ['eager_input_streaming' => true]) : $tool, $body['tools']);
    }
    if (data_get($body, 'input.0.role') === 'system') {
        $instructions = ['role' => 'developer', 'content' => [['type' => 'input_text', 'text' => data_get($body, 'input.0.content')]]];
        $body['input'] = [$instructions, ...array_slice((array) $body['input'], 1)];
    }

    return $body;
}

it('reads each provider as its cases say', function (string $wire, array $case) {
    Sleep::fake();
    /** @var array{provider: array<string, mixed>, request: array{model?: string, instructions?: string, max_tokens?: int, messages: list<array<string, mixed>>, tools?: list<array{name: string, description: string, parameters: array<string, mixed>}>}, answers: list<array<string, mixed>>, events: list<array<string, mixed>>, error?: array{status?: int, hides?: list<string>}, sends?: array{method: string, url: string, headers: array<string, string>, body: array<string, mixed>}} $case */
    $answers = array_map(caseAnswer(...), $case['answers']);
    Http::fake(function () use (&$answers) {
        return array_shift($answers) ?? throw new RuntimeException('The wire asked once too often.');
    });
    Http::preventStrayRequests();

    $heard = new HeardStep;
    $answer = $failure = null;
    try {
        $answer = providerOfWire($wire, $case['provider'], $case['request']['model'] ?? null)->step(
            $case['request']['instructions'] ?? '',
            caseMessages($case['request']['messages']),
            array_map(fn (array $tool): ModelTool => new ModelTool($tool['name'], $tool['description'], $tool['parameters']), $case['request']['tools'] ?? []),
            $heard,
            $case['request']['max_tokens'] ?? null,
        );
    } catch (ProviderFailed $exception) {
        $failure = $exception;
    }

    $expected = new Collection($case['events']);
    $counted = fn (array $event): array => array_diff_key($event, array_flip(['cache_read_input_tokens', 'cache_write_input_tokens', 'reasoning_tokens']));
    expect($heard->events)->toBe($expected->whereIn('type', ['text_delta', 'usage'])->map($counted)->values()->all());
    Http::assertSentCount(count($case['answers']));
    if (isset($case['sends'])) {
        ['url' => $url, 'body' => $body] = $case['sends'];
        Http::recorded()->each(function (array $exchange) use ($url, $body): void {
            [$request] = $exchange;
            expect($request->url())->toBe($url)->and(asCases($request->data()))->toEqual($body);
        });
    }

    if (isset($case['error'])) {
        assert($failure instanceof ProviderFailed);
        expect($failure->status)->toBe($case['error']['status'] ?? null)
            ->and($failure->getPrevious())->toBeNull();
        foreach ($case['error']['hides'] ?? [] as $hidden) {
            expect((string) $failure)->not->toContain($hidden);
        }

        return;
    }
    expect($failure)->toBeNull();
    $calls = array_map(fn (ModelCall $call): array => ['id' => $call->id, 'name' => $call->name, 'arguments' => $call->arguments], $answer->calls ?? []);
    /** @var array{text: string, tool_calls: list<array<string, mixed>>, finish_reason: string, replay_blocks: list<array<string, mixed>>} $finish */
    $finish = $expected->firstWhere('type', 'finish');
    expect($answer?->text)->toBe($finish['text'])
        ->and($calls)->toEqual($finish['tool_calls'])
        ->and($answer?->reason->value)->toBe($finish['finish_reason'])
        ->and($answer?->replay)->toEqual($finish['replay_blocks']);
})->with(providerCases());

it('holds to the limits that every wire shares', function () {
    /** @var array{attempts: int, idleSeconds: int, eventBytes: int} $limits */
    $limits = json_decode((string) file_get_contents(Contract::root().'/conformance/assistant/providers/limits.json'), true);

    expect(EventStream::IDLE_SECONDS)->toBe($limits['idleSeconds'])
        ->and(EventStream::EVENT_BYTES)->toBe($limits['eventBytes']);
});

it('sends a tool with its whole schema, and the reasoning before the calls it led to', function (string $wire, string $tools, string $messages) {
    Http::fake(['*' => Http::response('', 400)]);
    $schema = ['type' => 'object', 'properties' => ['values' => ['type' => 'object', 'additionalProperties' => true], 'kind' => ['oneOf' => [['const' => 'a', 'title' => 'A'], ['type' => 'null']]]], 'required' => ['values']];
    $messages_ = [
        new UserMessage('Publish it.'),
        new AssistantMessage('', new Collection([new ToolCall('c1', 'run-action', ['resource' => 'posts'], 'c1')]), [['type' => 'reasoning', 'id' => 'rs_1']]),
        new ToolResultMessage(new Collection([new ToolResult('c1', 'run-action', [], 'Declined.', 'c1', failed: true)])),
    ];

    expect(fn () => providerOfWire($wire, ['api_key' => 'key', 'base_url' => 'https://ai.test/v1'], 'model')->step('Act.', $messages_, [new ModelTool('update-record', 'Updates.', $schema)], new HeardStep))
        ->toThrow(ProviderFailed::class, 'status 400');

    Http::assertSent(function (Request $request) use ($wire, $tools, $messages, $schema): bool {
        /** @var array<string, mixed> $sent */
        $sent = $request->data();
        expect(data_get($sent, $tools))->toBe($schema);
        if ($wire === 'openai') {
            expect($sent['store'])->toBeFalse();
        }
        if ($wire !== 'openai-compatible') {
            expect(json_encode(data_get($sent, $messages)))->toMatch('/"id":"rs_1".*run-action/');
        }

        return $request->hasHeader($wire === 'anthropic' ? 'x-api-key' : 'Authorization');
    });
})->with([
    'anthropic' => ['anthropic', 'tools.0.input_schema', 'messages'],
    'openai' => ['openai', 'tools.0.parameters', 'input'],
    'openai-compatible' => ['openai-compatible', 'tools.0.function.parameters', 'messages'],
]);

it('waits as long as the provider asks, a second at a time', function () {
    Sleep::fake();
    Http::fake(['*' => Http::sequence()->push('', 503, ['Retry-After' => '3'])->push('', 529)->push('', 503)]);
    $heard = new HeardStep;

    expect(fn () => providerOfWire('openai', ['api_key' => 'key'], 'model')->step('', [new UserMessage('Hi')], [], $heard))->toThrow(ProviderFailed::class, 'status 503');

    expect($heard->waits)->toBe([3.0, 1.0]);
    Sleep::assertSequence([Sleep::for(1)->second(), Sleep::for(1)->second(), Sleep::for(1)->second(), Sleep::for(1)->second()]);
});

it('hears each second that a provider thinks', function () {
    $server = proc_open([PHP_BINARY, __DIR__.'/../Fixtures/slow-provider.php'], [0 => ['pipe', 'r'], 1 => ['pipe', 'w']], $pipes);
    assert(is_resource($server));
    $address = trim((string) fgets($pipes[1]));

    // The provider goes on once the listener has heard two quiet seconds after its first words.
    $heard = new class($pipes[0]) extends HeardStep
    {
        public int $quiet = 0;

        /** @param resource $provider */
        public function __construct(private $provider) {}

        public function beat(int $seconds = 0): void
        {
            parent::beat($seconds);
            if ($this->events !== [] && ++$this->quiet === 2) {
                fwrite($this->provider, "\n");
            }
        }
    };
    $answer = providerOfWire('openai-compatible', ['base_url' => "http://{$address}/v1"], 'model')->step('', [new UserMessage('Hi')], [], $heard);
    proc_terminate($server);

    expect($answer->text)->toBe('Four posts.')->and($heard->quiet)->toBeGreaterThanOrEqual(2);
});

it('hears each read of an answer that comes without a pause, and reads one of a bounded size', function () {
    $sent = 0;
    $event = ': '.str_repeat('a', 1 << 19)."\n\n";
    $body = new PumpStream(function () use (&$sent, $event): ?string {
        $sent += strlen($event);

        return $sent > 2 * EventStream::STEP_BYTES ? null : $event;
    });
    $heard = new HeardStep;

    expect(fn () => iterator_to_array((new EventStream($body, $heard))->events()))->toThrow(ProviderFailed::class, 'more than 32 MB')
        ->and($sent)->toBeLessThan(EventStream::STEP_BYTES + 2 * strlen($event))
        ->and($heard->beats)->toBeGreaterThan(1000);
});
