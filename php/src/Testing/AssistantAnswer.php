<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Schema\MessageStatus;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpFoundation\StreamedResponse;

/** An answer of the panel's assistant, whose stream the test read to its end. */
final readonly class AssistantAnswer
{
    /** @var list<array<string, mixed>> The chunks of the stream. */
    public array $chunks;

    /** @param TestResponse<Response> $response */
    private function __construct(public TestResponse $response)
    {
        $chunks = [];
        foreach ($response->baseResponse instanceof StreamedResponse ? explode("\n\n", $response->streamedContent()) : [] as $event) {
            if (str_starts_with($event, 'data: {')) {
                /** @var array<string, mixed> $chunk */
                $chunk = json_decode(substr($event, 6), associative: true, flags: JSON_THROW_ON_ERROR);
                $chunks[] = $chunk;
            }
        }
        $this->chunks = $chunks;
    }

    /**
     * @internal
     *
     * @param  TestResponse<Response>  $response
     */
    public static function of(TestResponse $response): self
    {
        return new self($response);
    }

    public function conversation(): ?string
    {
        $id = data_get($this->chunks[0] ?? null, 'messageMetadata.conversationId');

        return is_string($id) ? $id : null;
    }

    public function text(): string
    {
        return implode('', $this->texts('text-delta', 'delta'));
    }

    /** @return list<string> The IDs of the proposals that wait for the user. */
    public function waiting(): array
    {
        return array_values(array_diff($this->texts('tool-approval-request', 'approvalId'), $this->texts('tool-approval-response', 'approvalId')));
    }

    public function assertHttpStatus(int $status): self
    {
        $this->response->assertStatus($status);

        return $this;
    }

    /** Asserts how the answer ended, such as `MessageStatus::AwaitingApproval`. */
    public function assertStatus(MessageStatus $status): self
    {
        $this->response->assertOk();
        Assert::assertSame($status->value, data_get(array_last($this->chunks), 'messageMetadata.status'), "The answer didn't end as {$status->value}.".FailureCause::of($this->response));

        return $this;
    }

    /** Asserts that the answer failed, telling the user so. */
    public function assertFailed(string $error): self
    {
        $this->assertStatus(MessageStatus::Failed);
        Assert::assertSame([$error], array_column($this->ofType('error'), 'errorText'));

        return $this;
    }

    public function assertText(string $text): self
    {
        Assert::assertStringContainsString($text, $this->text());

        return $this;
    }

    /** Asserts that the answer called the tool, and that the call ran. */
    public function assertToolCalled(string $tool): self
    {
        Assert::assertNotSame([], $this->called('tool-output-available', $tool), "No call of [{$tool}] ran.".FailureCause::of($this->response));

        return $this;
    }

    /** Asserts that a call of the tool failed or was refused, with words that hold the error's. */
    public function assertToolError(string $tool, string $error): self
    {
        $errors = array_column($this->called('tool-output-error', $tool), 'errorText');
        Assert::assertTrue(array_any($errors, fn (mixed $told): bool => is_string($told) && str_contains($told, $error)), "No call of [{$tool}] failed with [{$error}]: ".json_encode($errors));

        return $this;
    }

    /**
     * Asserts that a call of the tool waits for the user.
     *
     * @param  list<string>|null  $records  The titles of the records that it shows.
     */
    public function assertProposed(string $tool, ?array $records = null): self
    {
        $proposed = $this->called('tool-approval-request', $tool);
        Assert::assertNotSame([], $proposed, "No call of [{$tool}] waits for the user.");
        if ($records !== null) {
            Assert::assertContains($records, array_map(fn (array $asked): array => array_column((array) data_get($asked, 'approvalDescriptor.records', []), 'title'), $proposed));
        }

        return $this;
    }

    public function assertNothingProposed(): self
    {
        Assert::assertSame([], $this->waiting(), 'A call waits for the user.');

        return $this;
    }

    /** @return list<array<string, mixed>> */
    public function called(string $chunk, string $tool): array
    {
        $this->response->assertOk();
        $ids = array_column(array_filter($this->ofType('tool-input-available'), fn (array $call): bool => $call['toolName'] === $tool), 'toolCallId');

        return array_values(array_filter($this->ofType($chunk), fn (array $of): bool => in_array($of['toolCallId'], $ids, true)));
    }

    /** @return list<string> */
    private function texts(string $chunk, string $member): array
    {
        return array_values(array_filter(array_column($this->ofType($chunk), $member), is_string(...)));
    }

    /** @return list<array<string, mixed>> */
    private function ofType(string $type): array
    {
        return array_values(array_filter($this->chunks, fn (array $chunk): bool => $chunk['type'] === $type));
    }
}
