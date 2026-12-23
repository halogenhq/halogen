<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Generator;
use Laravel\Ai\Contracts\Tool;
use Laravel\Ai\Gateway\Anthropic\AnthropicGateway;
use Laravel\Ai\Messages\AssistantMessage;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Providers\Provider;
use Laravel\Ai\Responses\Data\FinishReason;

/**
 * The Messages API.
 *
 * @internal
 */
final class AnthropicWire extends AnthropicGateway
{
    use ReadsAnswers;

    /** @return array<mixed> */
    protected function mapTool(Tool $tool, Provider $provider, bool $defer = false): array
    {
        return $tool instanceof ModelTool
            ? ['name' => $tool->name(), 'description' => $tool->description(), 'input_schema' => $tool->input]
            : parent::mapTool($tool, $provider, $defer);
    }

    /**
     * The SDK sends an assistant's replay blocks in place of its message.
     *
     * @param  array<mixed>  $mapped
     */
    protected function mapAssistantMessage(AssistantMessage|Message $message, array &$mapped): void
    {
        if (! $message instanceof AssistantMessage || $message->replayBlocks === []) {
            parent::mapAssistantMessage($message, $mapped);

            return;
        }
        $own = [];
        parent::mapAssistantMessage(new AssistantMessage((string) $message->content, $message->toolCalls), $own);
        $mapped[] = ['role' => 'assistant', 'content' => [...$message->replayBlocks, ...(array) data_get($own, '0.content', [])]];
    }

    private function read(Generator $events): ModelAnswer
    {
        $text = '';
        $calls = [];
        $blocks = [];
        $reason = null;
        $usage = [];
        foreach ($events as $event) {
            $type = $event['type'] ?? null;
            $index = is_int($event['index'] ?? null) ? $event['index'] : 0;
            $delta = $event['delta'] ?? [];
            if ($type === 'message_start') {
                $usage = (array) data_get($event, 'message.usage', []);
                $this->tokens($usage);
            } elseif ($type === 'content_block_start') {
                $blocks[$index] = ['block' => (array) ($event['content_block'] ?? []), 'input' => ''];
            } elseif ($type === 'content_block_delta' && isset($blocks[$index])) {
                $written = self::string($delta, 'text');
                if ($written !== '') {
                    $text .= $written;
                    $this->listener->text($written);
                }
                $blocks[$index]['input'] .= self::string($delta, 'partial_json');
                foreach (['thinking', 'signature'] as $name) {
                    $more = self::string($delta, $name);
                    if ($more !== '') {
                        $blocks[$index]['block'][$name] = self::string($blocks[$index]['block'], $name).$more;
                    }
                }
            } elseif ($type === 'content_block_stop' && isset($blocks[$index]) && ($blocks[$index]['block']['type'] ?? null) === 'tool_use') {
                ['block' => $block, 'input' => $input] = $blocks[$index];
                $calls[] = ModelCall::written(self::string($block, 'id'), self::string($block, 'name'), $input);
            } elseif ($type === 'message_delta') {
                $reason = self::string($delta, 'stop_reason') ?: $reason;
                $usage = [...$usage, ...(array) ($event['usage'] ?? [])];
                $this->tokens($usage);
            } elseif ($type === 'error') {
                throw ProviderFailed::refused();
            } elseif ($type === 'message_stop') {
                $kept = array_filter(array_column($blocks, 'block'), fn (array $block): bool => in_array($block['type'] ?? null, ['thinking', 'redacted_thinking'], true));

                /** @var list<array<string, mixed>> $replay */
                $replay = array_values($kept);

                return new ModelAnswer($text, $calls, match ($reason) {
                    'end_turn', 'stop_sequence' => FinishReason::Stop,
                    'tool_use' => FinishReason::ToolCalls,
                    'max_tokens', 'model_context_window_exceeded' => FinishReason::Length,
                    'refusal' => FinishReason::ContentFilter,
                    default => FinishReason::Unknown,
                }, $replay);
            }
        }

        throw ProviderFailed::ended();
    }

    /** @param array<mixed> $usage */
    private function tokens(array $usage): void
    {
        $this->listener->used(
            self::count($usage, 'input_tokens') + self::count($usage, 'cache_creation_input_tokens') + self::count($usage, 'cache_read_input_tokens'),
            self::count($usage, 'output_tokens'),
        );
    }
}
