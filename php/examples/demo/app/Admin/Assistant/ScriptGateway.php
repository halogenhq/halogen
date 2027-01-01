<?php

declare(strict_types=1);

namespace App\Admin\Assistant;

use App\Admin\Plural;
use App\Enums\Role;
use Generator;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Support\Str;
use Laravel\Ai\Contracts\Gateway\StepTextGateway;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Gateway\StepContext;
use Laravel\Ai\Gateway\StepResponse;
use Laravel\Ai\Gateway\TextGenerationOptions;
use Laravel\Ai\Messages\AssistantMessage;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Messages\ToolResultMessage;
use Laravel\Ai\Messages\UserMessage;
use Laravel\Ai\Providers\OpenAiCompatibleProvider;
use Laravel\Ai\Responses\Data\FinishReason;
use Laravel\Ai\Responses\Data\Meta;
use Laravel\Ai\Responses\Data\TextUsage;
use Laravel\Ai\Responses\Data\ToolCall;
use Laravel\Ai\Responses\Data\ToolResult;
use Laravel\Ai\Streaming\Events\TextDelta;
use LogicException;

/**
 * Answers the script's questions in the model's place, so that a visitor and CI need no provider's key: with real calls of the
 * panel's tools, and in the user's language.
 */
final readonly class ScriptGateway implements StepTextGateway
{
    private Script $script;

    public function __construct(private Role $role)
    {
        $this->script = Script::read();
    }

    public static function provider(Role $role): TextProvider
    {
        return (new OpenAiCompatibleProvider(['driver' => 'script', 'name' => 'script', 'key' => '', 'models' => ['text' => ['default' => 'script']]], app(Dispatcher::class)))->useTextGateway(new self($role));
    }

    public function generateTextStep(TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): StepResponse
    {
        throw new LogicException('The assistant streams each step.');
    }

    public function generateStreamStep(string $invocationId, TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): Generator
    {
        /** @var list<Message> $messages */
        [$text, $calls] = $tools === [] ? [$this->discuss((string) array_last($messages)?->content), []] : $this->answer($messages);
        $words = $text === '' ? [] : explode(' ', $text);
        $half = intdiv(count($words) + 1, 2);
        foreach (array_filter([implode(' ', array_slice($words, 0, $half)), count($words) > $half ? ' '.implode(' ', array_slice($words, $half)) : '']) as $delta) {
            yield new TextDelta((string) Str::uuid7(), 'text', $delta, 0);
        }

        // The run estimates a step that counts no token, and scripted answers would spend the day's budget.
        return new StepResponse($text, $calls, $calls === [] ? FinishReason::Stop : FinishReason::ToolCalls, new TextUsage(1, 0), new Meta('script', 'script'));
    }

    /** Lists what a record's discussion asks, by its question marks. */
    private function discuss(string $prompt): string
    {
        $script = $this->script->discussion;
        $question = (string) preg_replace('/^\s*@('.preg_quote(__('Assistant'), '/').'|Assistant)[\s,:]*/iu', '', Str::before($prompt, "\n\n<context>"));
        if (! Script::isAsked($script['ask'], $question)) {
            return __($script['otherwise']);
        }
        $lines = [];
        foreach (explode("\n", Str::after($prompt, "\n\n<context>\n")) as $line) {
            $message = json_decode($line, associative: true);
            if (is_array($message) && is_string($text = $message['text'] ?? null) && str_contains($text, '?')) {
                $lines[] = '- **'.(is_string($message['author']) ? $message['author'] : __('Former user')).'**: '.$text;
            }
        }

        return $lines === [] ? __($script['none']) : __($script['say'], ['messages' => implode("\n", $lines)]);
    }

    /**
     * @param  list<Message>  $messages
     * @return array{string, list<ToolCall>} The next step of the question that the last message of the user's asks.
     */
    private function answer(array $messages): array
    {
        $asked = array_find_key(array_reverse($messages, preserve_keys: true), fn (Message $message): bool => $message instanceof UserMessage);
        $question = $asked === null ? null : $this->script->question($this->role, Str::before((string) $messages[$asked]->content, "\n\n<context>"));
        if ($question === null) {
            return [$this->otherwise(), []];
        }
        $since = array_slice($messages, $asked + 1);
        $steps = [];
        foreach ($since as $message) {
            if ($message instanceof ToolResultMessage) {
                $steps[] = array_values($message->toolResults->map(self::read(...))->all());
            }
        }
        $refused = $this->refused($steps);
        if ($refused !== null) {
            return [__($refused), []];
        }
        $step = $question['steps'][count(array_filter($since, fn (Message $message): bool => $message instanceof AssistantMessage))] ?? [];
        $outputs = new ScriptOutputs(array_merge([], ...$steps));
        $calls = [];
        // Each step numbers its calls from 0 again, as some providers do.
        foreach ($step['calls'] ?? [] as $at => $call) {
            if (! isset($call['when']) || $outputs->count($call['when']) !== 0) {
                $calls[] = new ToolCall("call_{$at}", $call['tool'], $outputs->input($call['input']));
            }
        }
        if ($calls === [] && isset($step['none'])) {
            return [__($step['none']), []];
        }
        $words = $step['say'] ?? '';
        $count = isset($step['count']) ? (int) $outputs->count($step['count']) : null;
        $said = match (true) {
            $words === '' => '',
            $count === null => __($words),
            default => Plural::of($count, $step['one'] ?? $words, $words),
        };

        return [$outputs->filled($said), $calls];
    }

    /**
     * What ends the script early: a call that failed, or the last proposals that the user declined.
     *
     * @param  list<list<mixed>>  $steps  What the calls of each returned.
     */
    private function refused(array $steps): ?string
    {
        $errors = array_filter(array_map(self::error(...), array_merge([], ...$steps)));
        $failed = array_find($errors, fn (string $error): bool => $error !== 'declined');
        if ($failed !== null) {
            return $this->script->failed[$failed] ?? $this->script->failed['default'];
        }
        $last = array_last($steps) ?? [];
        $declined = count(array_filter($last, fn (mixed $output): bool => self::error($output) === 'declined'));

        return match ($declined) {
            0 => null,
            count($last) => $this->script->declined,
            default => $this->script->declinedSome,
        };
    }

    private function otherwise(): string
    {
        $questions = array_map(fn (string $question): string => '- '.__($question), $this->script->suggestions($this->role));

        return $questions === [] ? __($this->script->otherwiseNone) : __($this->script->otherwise, ['questions' => implode("\n", $questions)]);
    }

    private static function read(ToolResult $result): mixed
    {
        return is_string($result->result) ? json_decode($result->result, associative: true) : $result->result;
    }

    private static function error(mixed $output): ?string
    {
        $error = is_array($output) ? $output['error'] ?? null : null;

        return is_string($error) ? $error : null;
    }
}
