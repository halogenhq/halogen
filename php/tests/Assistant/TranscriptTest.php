<?php

declare(strict_types=1);

use Halogen\Assistant\StoredParts;
use Halogen\Assistant\Transcript;
use Halogen\Schema\AbortChunk;
use Halogen\Schema\Absent;
use Halogen\Schema\ConversationMessageMetadata;
use Halogen\Schema\ErrorChunk;
use Halogen\Schema\FinishChunk;
use Halogen\Schema\Map;
use Halogen\Schema\MessageMetadataChunk;
use Halogen\Schema\Proposal;
use Halogen\Schema\StartChunk;
use Halogen\Schema\ToolOutput;
use Halogen\Schema\WaitChunk;
use Halogen\Schema\WaitChunkData;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Contract\Reader;

/** @return iterable<string, array{stdClass}> */
function streamCases(): iterable
{
    foreach ((array) glob(Contract::root().'/conformance/assistant/streams/*.json') as $path) {
        $name = basename((string) $path, '.json');
        if ($name !== 'case.schema') {
            $case = json_decode((string) file_get_contents((string) $path), flags: JSON_THROW_ON_ERROR);
            assert($case instanceof stdClass);
            yield $name => [$case];
        }
    }
}

/**
 * The run's events through the transcript, with the parts after each event.
 *
 * @return array{list<mixed>, list<string>}
 */
function streamedChunks(mixed $events): array
{
    $transcript = new Transcript;
    $chunks = [];
    $states = [];
    assert(is_array($events));
    foreach ($events as $event) {
        /** @var object{event: string, messageId: string, metadata: object, delta: string, toolCallId: string, toolName: string, title: ?string, input: object, approvalId: string, proposal: object, approved: bool, reason: ?string, output: object, errorText: string, seconds: int} $event */
        $read = function (string $name) use ($event): ConversationMessageMetadata {
            $metadata = Reader::read('ConversationMessageMetadata', get_object_vars($event)[$name]);
            assert($metadata instanceof ConversationMessageMetadata);

            return $metadata;
        };
        $output = isset($event->output) ? Reader::read('ToolOutput', $event->output) : null;
        array_push($chunks, ...match ($event->event) {
            'start' => [new StartChunk($event->messageId, $read('metadata'))],
            'step-start' => $transcript->stepStart(),
            'text' => $transcript->text($event->delta),
            'call' => $transcript->call($event->toolCallId, $event->toolName, new Map(get_object_vars($event->input)), $event->title ?? Absent::Property),
            'proposal' => $transcript->propose($event->toolCallId, $event->approvalId, StoredParts::proposal($event->proposal)),
            'answer' => $transcript->answer($event->approvalId, $event->approved, $event->reason ?? Absent::Property),
            'output' => $output instanceof ToolOutput ? $transcript->output($event->toolCallId, $output) : [],
            'failure' => $transcript->fail($event->toolCallId, $event->errorText),
            'denied' => $transcript->deny($event->toolCallId),
            'status' => [new MessageMetadataChunk($read('metadata'))],
            'step-end' => $transcript->stepEnd(),
            'wait' => [new WaitChunk(new WaitChunkData($event->seconds))],
            'error' => [new ErrorChunk($event->errorText)],
            'stop' => [...$transcript->closeText(), new AbortChunk($event->reason ?? Absent::Property)],
            'end' => [...$transcript->closeText(), new FinishChunk($read('metadata'))],
            default => throw new UnexpectedValueException($event->event),
        });
        $states[] = StoredParts::write($transcript->parts);
    }

    return [$chunks, $states];
}

function sameJson(mixed $actual, mixed $expected): void
{
    expect(json_decode((string) json_encode($actual), true))->toEqual(json_decode((string) json_encode($expected), true));
}

it('writes the chunks and the message of each case', function (stdClass $case) {
    [$chunks, $states] = streamedChunks($case->events);

    sameJson($chunks, $case->chunks);
    assert($case->message instanceof stdClass);
    sameJson(json_decode((string) end($states)), $case->message->parts);
})->with(streamCases(...));

it('reaches the same parts from any state of the row', function (stdClass $case) {
    [, $states] = streamedChunks($case->events);
    $last = (string) end($states);

    foreach ($states as $state) {
        $transcript = new Transcript;
        $transcript->advance(StoredParts::read($state));
        expect(StoredParts::write($transcript->parts))->toBe($state);

        $transcript->advance(StoredParts::read($last));
        expect(StoredParts::write($transcript->parts))->toBe($last);
    }
})->with(streamCases(...));

it('replays the calls of a step before their proposals', function () {
    $call = fn (string $id): object => (object) ['event' => 'call', 'toolCallId' => $id, 'toolName' => 'run-action', 'input' => (object) []];
    $proposal = fn (string $id): object => (object) ['event' => 'proposal', 'toolCallId' => $id, 'approvalId' => "approval-{$id}", 'proposal' => new Proposal('2026-12-17T10:30:00Z', 'Publish', [], 'Publish 1 post')];
    $proposed = fn (string $id): object => (object) [...(array) $proposal($id), 'proposal' => json_decode((string) json_encode(((array) $proposal($id))['proposal']))];
    [$chunks, $states] = streamedChunks([
        (object) ['event' => 'step-start'], $call('a'), $call('b'), $proposed('a'), $proposed('b'), (object) ['event' => 'step-end'],
    ]);

    $transcript = new Transcript;
    $replayed = [...$transcript->advance(StoredParts::read($states[4])), ...$transcript->stepEnd()];
    sameJson($replayed, $chunks);
});

it('replays a waiting answer as its run gave it', function () {
    $case = iterator_to_array(streamCases())['runs-what-the-user-approved'][0];
    [, $states] = streamedChunks($case->events);

    $transcript = new Transcript;
    $replayed = [...$transcript->advance(StoredParts::read($states[4])), ...$transcript->stepEnd()];
    assert(is_array($case->chunks));
    sameJson($replayed, array_slice($case->chunks, 1, 7));
});
