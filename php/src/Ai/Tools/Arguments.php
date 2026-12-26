<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Http\ClosureRule;
use Illuminate\Support\Facades\Validator;

/**
 * What a call of a tool sent, each of the type that the tool takes.
 *
 * @internal
 */
final readonly class Arguments
{
    /** @param array<string, mixed> $sent Without those that were null. */
    private function __construct(private array $sent) {}

    /**
     * @param  array<mixed>  $sent
     *
     * @throws ToolError
     */
    public static function of(Tool $tool, array $sent): self
    {
        $arguments = $tool->arguments();
        $unknown = array_diff(array_keys($sent), array_keys($arguments));
        if ($unknown !== []) {
            throw ToolError::invalidArguments('the tool takes no `'.implode('`, `', $unknown).'`.');
        }
        $validator = Validator::make($sent, ClosureRule::in(array_map(fn (Argument $argument): array => $argument->rules(), $arguments)));
        if ($validator->fails()) {
            throw ToolError::invalidArguments(implode(' ', $validator->errors()->all()));
        }

        /** @var array<string, mixed> $sent */
        return new self(array_filter($sent, fn (mixed $value): bool => $value !== null));
    }

    public function has(string $name): bool
    {
        return isset($this->sent[$name]);
    }

    /** @return list<string> */
    public function names(): array
    {
        return array_keys($this->sent);
    }

    public function text(string $name): ?string
    {
        $value = $this->sent[$name] ?? null;

        return is_string($value) || is_int($value) ? (string) $value : null;
    }

    public function required(string $name): string
    {
        return $this->text($name) ?? throw ToolError::invalidArguments("`{$name}` is missing.");
    }

    public function isOn(string $name): bool
    {
        return ($this->sent[$name] ?? null) === true;
    }

    /** @return list<string> Each once. */
    public function keys(): array
    {
        $keys = $this->sent['keys'] ?? [];

        return is_array($keys) ? array_values(array_unique(array_map(strval(...), array_filter($keys, is_scalar(...))))) : [];
    }

    /** @return array<string, mixed> */
    public function map(string $name): array
    {
        $value = $this->sent[$name] ?? [];

        /** @var array<string, mixed> */
        return is_array($value) ? $value : [];
    }
}
