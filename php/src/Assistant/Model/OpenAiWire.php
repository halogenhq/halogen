<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Generator;
use Laravel\Ai\Contracts\Tool;
use Laravel\Ai\Gateway\OpenAi\OpenAiGateway;
use Laravel\Ai\Messages\AssistantMessage;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Providers\Provider;
use Laravel\Ai\Responses\Data\FinishReason;

/**
 * The Responses API.
 *
 * @internal
 */
final class OpenAiWire extends OpenAiGateway
{
    use ReadsAnswers;

    // OpenAI keeps nothing of a conversation.
    protected function isStateless(Provider $provider): bool
    {
        return true;
    }

    /** @return array<mixed> */
    protected function mapTool(Tool $tool, bool $defer = false): array
    {
        return $tool instanceof ModelTool
            ? ['type' => 'function', 'name' => $tool->name(), 'description' => $tool->description(), 'strict' => false, 'parameters' => $tool->input]
            : parent::mapTool($tool, $defer);
    }

    /**
     * The SDK sends an assistant's replay blocks in place of its message, and its calls before its text.
     *
     * @param  array<mixed>  $input
     */
    protected function mapAssistantMessage(AssistantMessage|Message $message, array &$input, Provider $provider): void
    {
        if (! $message instanceof AssistantMessage) {
            parent::mapAssistantMessage($message, $input, $provider);

            return;
        }
        array_push($input, ...$message->replayBlocks);
        parent::mapAssistantMessage(new AssistantMessage((string) $message->content), $input, $provider);
        parent::mapAssistantMessage(new AssistantMessage('', $message->toolCalls), $input, $provider);
    }

    private function read(Generator $events): ModelAnswer
    {
        $text = '';
        $refused = false;
        $calls = [];
        $replay = [];
        foreach ($events as $event) {
            $type = $event['type'] ?? null;
            $item = (array) ($event['item'] ?? []);
            if ($type === 'response.output_text.delta' || $type === 'response.refusal.delta') {
                $refused = $refused || $type === 'response.refusal.delta';
                $delta = self::string($event, 'delta');
                if ($delta !== '') {
                    $text .= $delta;
                    $this->listener->text($delta);
                }
            } elseif ($type === 'response.output_item.done' && ($item['type'] ?? null) === 'function_call') {
                $calls[] = ModelCall::written(self::string($item, 'call_id'), self::string($item, 'name'), self::string($item, 'arguments'));
            } elseif ($type === 'response.output_item.done' && ($item['type'] ?? null) === 'reasoning') {
                /** @var array<string, mixed> $item */
                $replay[] = $item;
            } elseif ($type === 'error' || $type === 'response.failed') {
                throw ProviderFailed::refused();
            } elseif ($type === 'response.completed' || $type === 'response.incomplete') {
                $this->listener->used(self::count($event, 'response.usage.input_tokens'), self::count($event, 'response.usage.output_tokens'));

                return new ModelAnswer($text, $calls, match (true) {
                    $refused, data_get($event, 'response.incomplete_details.reason') === 'content_filter' => FinishReason::ContentFilter,
                    $type === 'response.incomplete' => FinishReason::Length,
                    $calls !== [] => FinishReason::ToolCalls,
                    default => FinishReason::Stop,
                }, $replay);
            }
        }

        throw ProviderFailed::ended();
    }
}
