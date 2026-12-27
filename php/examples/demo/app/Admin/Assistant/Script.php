<?php

declare(strict_types=1);

namespace App\Admin\Assistant;

use App\Enums\Role;
use LogicException;

/**
 * The questions that the newsroom's assistant answers without a model, each with the calls of its steps.
 *
 * @phpstan-type Call array{tool: string, when?: string, input: array<string, mixed>}
 * @phpstan-type Step array{say?: string, one?: string, count?: string, calls?: list<Call>, none?: string}
 * @phpstan-type Discussion array{ask: string, say: string, none: string, otherwise: string}
 * @phpstan-type Question array{ask: string, roles: list<string>, steps: list<Step>}
 */
final readonly class Script
{
    /**
     * @param  list<Question>  $questions
     * @param  Discussion  $discussion
     * @param  array<string, string>  $failed  By the code of a call's error, or `default`.
     */
    private function __construct(public array $questions, public array $discussion, public string $otherwise, public string $otherwiseNone, public array $failed, public string $declined, public string $declinedSome) {}

    public static function read(): self
    {
        /** @var array{questions: list<Question>, discussion: Discussion, otherwise: string, otherwiseNone: string, failed: array<string, string>, declined: string, declinedSome: string} $script */
        $script = json_decode((string) file_get_contents(resource_path('assistant/script.json')), associative: true, flags: JSON_THROW_ON_ERROR);

        return new self($script['questions'], $script['discussion'], $script['otherwise'], $script['otherwiseNone'], $script['failed'], $script['declined'], $script['declinedSome']);
    }

    /** @return list<string> The questions that the role may ask. */
    public function suggestions(Role $role): array
    {
        return array_column($this->of($role), 'ask');
    }

    /** @return Question|null The one that the words ask, in the user's language or in English. */
    public function question(Role $role, string $words): ?array
    {
        return array_find($this->of($role), fn (array $question): bool => self::isAsked($question['ask'], $words));
    }

    public static function isAsked(string $question, string $words): bool
    {
        return in_array(mb_strtolower(trim($words)), [mb_strtolower($question), mb_strtolower(__($question))], true);
    }

    /** @return array<string, mixed> The screen of that title, as `show-screen` takes it. */
    public function screen(string $title): array
    {
        foreach (array_merge([], ...array_column($this->questions, 'steps')) as $step) {
            foreach ($step['calls'] ?? [] as $call) {
                $input = $call['tool'] === 'show-screen' ? (new ScriptOutputs([]))->input($call['input']) : [];
                if (($input['title'] ?? null) === $title) {
                    return $input;
                }
            }
        }

        throw new LogicException("The script shows no screen [{$title}].");
    }

    /** @return list<Question> */
    private function of(Role $role): array
    {
        return array_values(array_filter($this->questions, fn (array $question): bool => in_array($role->value, $question['roles'], true)));
    }
}
