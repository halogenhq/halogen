<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Ai\Tools\Proposal;
use Halogen\Ai\Tools\Seals;
use Halogen\Ai\Tools\Tool;
use Halogen\Ai\Tools\ToolError;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Str;
use Laravel\Mcp\Transport\JsonRpcRequest;

/**
 * The user's yes to one call. A seal binds the question to the call and its caller, and the cache holds the arguments that
 * the question was about, which the answer runs on once.
 *
 * @internal
 */
final readonly class Confirmation
{
    /** The question, and its form's one field. */
    public const string FIELD = 'confirm';

    private const int SECONDS = 300;

    private string $digest;

    /** @var array<string, mixed>|null */
    private ?array $asked;

    /** @param array<mixed> $sent The call's arguments. */
    public function __construct(private JsonRpcRequest $request, private Seals $seals, private Tool $tool, private array $sent)
    {
        $this->digest = hash('sha256', json_encode(self::sorted($sent), JSON_THROW_ON_ERROR));
        $state = $request->get('requestState');
        $asked = is_string($state) ? $seals->open('confirmation', $state) : null;
        $this->asked = $asked !== null && $asked['tool'] === $tool->value && $asked['digest'] === $this->digest ? $asked : null;
    }

    /** @return array<mixed> Those of the question that the call answers, since what a selection matches may have changed. */
    public function arguments(): array
    {
        return $this->held() ?? $this->sent;
    }

    /**
     * False for a call that brings no answer, which asks for one.
     *
     * @throws ToolError
     */
    public function isGiven(): bool
    {
        if ($this->request->get('requestState') === null) {
            return false;
        }
        $invalid = new ToolError('invalid_confirmation', 'The confirmation is invalid, has expired, was used before or belongs to another call: call the tool again without it.');
        if ($this->asked === null) {
            throw $invalid;
        }
        $answers = $this->request->get('inputResponses');
        $answer = is_array($answers) ? $answers[self::FIELD] ?? null : null;
        if (! is_array($answer)) {
            return false;
        }
        $isAccepted = ($answer['action'] ?? null) === 'accept';
        if ($isAccepted && $this->asked['inPanel'] === true) {
            throw new ToolError('confirm_in_panel', 'The user confirms and runs this in the admin panel, which the link opened: it doesn\'t run from here.');
        }
        if (! $isAccepted || ! is_array($answer['content'] ?? null) || ($answer['content'][self::FIELD] ?? null) !== true) {
            throw new ToolError('cancelled', 'Cancelled by the user: nothing ran.');
        }
        if ($this->held() === null || ! Cache::add($this->key('used'), true, self::SECONDS)) {
            throw $invalid;
        }

        return true;
    }

    /**
     * @param  array<string, mixed>  $question
     * @return string What the client sends back with the answer.
     */
    public function ask(Proposal $proposal, array $question): string
    {
        /** @var array<string, mixed> $arguments */
        $arguments = $this->arguments();
        $id = (string) Str::ulid();
        Cache::put(self::keyOf($id, 'arguments'), $proposal->hold($arguments), self::SECONDS);

        return $this->seals->seal('confirmation', ['id' => $id, 'tool' => $this->tool->value, 'digest' => $this->digest, 'inPanel' => $question['mode'] === 'url'], self::SECONDS);
    }

    /** @return array<mixed>|null */
    private function held(): ?array
    {
        $held = $this->asked === null ? null : Cache::get($this->key('arguments'));

        return is_array($held) ? $held : null;
    }

    private function key(string $part): string
    {
        $id = $this->asked['id'] ?? null;

        return self::keyOf(is_string($id) ? $id : '', $part);
    }

    private static function keyOf(string $id, string $part): string
    {
        return "halogen.mcp.confirmation:{$id}:{$part}";
    }

    /** The same for the same members in another order. */
    private static function sorted(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        if (! array_is_list($value)) {
            ksort($value, SORT_STRING);
        }

        return array_map(self::sorted(...), $value);
    }
}
