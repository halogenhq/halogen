<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Illuminate\Contracts\Routing\UrlRoutable;
use Illuminate\Testing\TestResponse;
use LogicException;
use Symfony\Component\HttpFoundation\Response;

/** A conversation of the user whom `actingAs()` names with the panel's assistant, which the first message opens. */
final class AssistantTester
{
    private ?string $conversation = null;

    /** @var list<array<string, mixed>> */
    private array $shared = [];

    /**
     * @internal
     *
     * @param  Closure(string, string, array<mixed>, array<string, string>): TestResponse<Response>  $send
     */
    public function __construct(private readonly Closure $send, private readonly string $url) {}

    public function conversation(): ?string
    {
        return $this->conversation;
    }

    /** Goes on in a conversation, such as another user's. */
    public function in(string $conversation): self
    {
        $this->conversation = $conversation;

        return $this;
    }

    /** Shares a record with the next message, by the slug of its resource. */
    public function shareRecord(string $resource, UrlRoutable|string|int $record): self
    {
        return $this->share(['type' => 'record', 'resource' => $resource, 'key' => self::key($record)]);
    }

    /** Shares a list as a query, such as `filter[stage]=review`, shows it. */
    public function shareList(string $resource, string $query = ''): self
    {
        return $this->share(['type' => 'list', 'resource' => $resource, 'query' => $query]);
    }

    /** @param list<UrlRoutable|string|int> $records */
    public function shareSelection(string $resource, array $records): self
    {
        return $this->share(['type' => 'selection', 'resource' => $resource, 'selection' => ['keys' => array_map(self::key(...), $records)]]);
    }

    /**
     * Shares the form that the user edits, with its unsaved values.
     *
     * @param  array<string, mixed>  $values
     */
    public function shareForm(string $resource, array $values, UrlRoutable|string|int|null $record = null): self
    {
        return $this->share(['type' => 'form', 'resource' => $resource, 'values' => (object) $values, ...($record === null ? [] : ['key' => self::key($record)])]);
    }

    /** @param array<string, mixed> $context As the browser sends it. */
    public function share(array $context): self
    {
        $this->shared[] = $context;

        return $this;
    }

    /** Sends a message, with what was shared since the last, and reads the answer to its end. */
    public function send(string $text): AssistantAnswer
    {
        $body = ['text' => $text, ...($this->shared === [] ? [] : ['context' => $this->shared])];
        $this->shared = [];

        return $this->read($this->request('POST', $this->conversation === null ? '' : "/{$this->conversation}/messages", $body));
    }

    /** Approves each proposal of the answer that waits, and reads on. */
    public function approve(AssistantAnswer $answer): AssistantAnswer
    {
        return $this->answer(array_map(fn (string $id): array => ['id' => $id, 'approved' => true], $answer->waiting()));
    }

    /** Declines each proposal of the answer that waits, and reads on. */
    public function decline(AssistantAnswer $answer, ?string $reason = null): AssistantAnswer
    {
        return $this->answer(array_map(fn (string $id): array => ['id' => $id, 'approved' => false, ...($reason === null ? [] : ['reason' => $reason])], $answer->waiting()));
    }

    /**
     * Stops the answer that runs. In the `during()` of a reply, the conversation is the one that `in()` names.
     *
     * @return TestResponse<Response>
     */
    public function stop(): TestResponse
    {
        return $this->request('DELETE', "/{$this->known()}/run");
    }

    /** Reads the answer that runs, as a page that was reloaded does. */
    public function follow(): AssistantAnswer
    {
        return AssistantAnswer::of($this->request('GET', "/{$this->known()}/run"));
    }

    /**
     * The conversation with its messages.
     *
     * @return TestResponse<Response>
     */
    public function show(): TestResponse
    {
        return $this->request('GET', "/{$this->known()}");
    }

    /**
     * Sends a request to a path under the conversations.
     *
     * @param  array<mixed>  $body
     * @return TestResponse<Response>
     */
    public function request(string $method, string $path = '', array $body = []): TestResponse
    {
        return ($this->send)($method, $this->url.$path, $body, ['Accept' => 'application/json']);
    }

    /** @param list<array<string, mixed>> $answers */
    private function answer(array $answers): AssistantAnswer
    {
        return $this->read($this->request('POST', "/{$this->known()}/approvals", ['answers' => $answers]));
    }

    /** @param TestResponse<Response> $response */
    private function read(TestResponse $response): AssistantAnswer
    {
        $answer = AssistantAnswer::of($response);
        $this->conversation ??= $answer->conversation();

        return $answer;
    }

    private function known(): string
    {
        return $this->conversation ?? throw new LogicException('No message opened the conversation yet: `send()` one, or name it with `in()`.');
    }

    private static function key(UrlRoutable|string|int $record): string
    {
        $key = $record instanceof UrlRoutable ? $record->getRouteKey() : $record;

        return is_scalar($key) ? (string) $key : '';
    }
}
