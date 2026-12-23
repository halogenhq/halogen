<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Generator;
use Laravel\Ai\Contracts\Tool;
use Laravel\Ai\Gateway\OpenAiCompatible\OpenAiCompatibleGateway;
use Laravel\Ai\Providers\Provider;
use Laravel\Ai\Responses\Data\FinishReason;

/**
 * Chat Completions, as OpenAI-compatible endpoints speak them.
 *
 * @internal
 */
final class CompatibleWire extends OpenAiCompatibleGateway
{
    use ReadsAnswers;

    /** @return array<mixed> */
    protected function mapTool(Tool $tool): array
    {
        return $tool instanceof ModelTool
            ? ['type' => 'function', 'function' => ['name' => $tool->name(), 'description' => $tool->description(), 'parameters' => $tool->input]]
            : parent::mapTool($tool);
    }

    /** @return array<mixed> */
    protected function streamOptions(Provider $provider): array
    {
        return parent::streamOptions($provider) ?? ['include_usage' => true];
    }

    private function read(Generator $events): ModelAnswer
    {
        $text = '';
        $refused = false;
        $reason = null;
        /** @var list<array{index: ?int, id: string, name: string, arguments: string}> $calls */
        $calls = [];
        foreach ($events as $event) {
            if (isset($event['error'])) {
                throw ProviderFailed::refused();
            }
            $delta = data_get($event, 'choices.0.delta', []);
            foreach (['content', 'refusal'] as $name) {
                $written = self::string($delta, $name);
                if ($written !== '') {
                    $refused = $refused || $name === 'refusal';
                    $text .= $written;
                    $this->listener->text($written);
                }
            }
            foreach ((array) data_get($delta, 'tool_calls', []) as $call) {
                $calls = self::add($calls, $call);
            }
            $reason = self::string($event, 'choices.0.finish_reason') ?: $reason;
            if (isset($event['usage'])) {
                $this->listener->used(self::count($event, 'usage.prompt_tokens'), self::count($event, 'usage.completion_tokens'));
            }
        }
        if ($reason === null) {
            throw ProviderFailed::ended();
        }

        return new ModelAnswer(
            $text,
            array_map(fn (array $call): ModelCall => ModelCall::written($call['id'], $call['name'], $call['arguments']), $calls),
            match (true) {
                $refused, $reason === 'content_filter' => FinishReason::ContentFilter,
                $reason === 'length' => FinishReason::Length,
                $calls !== [] => FinishReason::ToolCalls,
                $reason === 'stop' => FinishReason::Stop,
                default => FinishReason::Unknown,
            },
        );
    }

    /**
     * A delta goes on with the call of its index, or the last call without one, unless it carries another call's ID, or
     * names a tool without an index or that call's ID.
     *
     * @param  list<array{index: ?int, id: string, name: string, arguments: string}>  $calls
     * @return list<array{index: ?int, id: string, name: string, arguments: string}>
     */
    private static function add(array $calls, mixed $delta): array
    {
        $index = data_get($delta, 'index');
        $index = is_int($index) ? $index : null;
        [$id, $name] = [self::string($delta, 'id'), self::string($delta, 'function.name')];
        $open = $index === null ? array_key_last($calls) : array_key_last(array_filter($calls, fn (array $call): bool => $call['index'] === $index));
        if ($open !== null) {
            $held = $calls[$open]['id'];
            $isAnother = $id !== '' && $held !== '' && $id !== $held;
            if ($isAnother || ($index === null && $name !== '' && ($id === '' || $id !== $held))) {
                $open = null;
            }
        }
        if ($open === null) {
            $open = count($calls);
            $calls[] = ['index' => $index, 'id' => '', 'name' => '', 'arguments' => ''];
        }
        $calls[$open] = [
            'index' => $calls[$open]['index'],
            'id' => $calls[$open]['id'] ?: $id,
            'name' => $calls[$open]['name'] ?: $name,
            'arguments' => $calls[$open]['arguments'].self::string($delta, 'function.arguments'),
        ];

        return $calls;
    }
}
