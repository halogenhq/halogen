<?php

declare(strict_types=1);

namespace App\Admin\Assistant;

use Illuminate\Support\Arr;
use LogicException;

/** What the calls of an answer returned, which the script names as `{n/pointer}`: the value at the pointer in the n-th's. */
final readonly class ScriptOutputs
{
    /** @param list<mixed> $outputs */
    public function __construct(private array $outputs) {}

    /**
     * A call's input with each value that it names in place.
     *
     * @param  array<string, mixed>  $input
     * @return array<string, mixed>
     */
    public function input(array $input): array
    {
        return array_map($this->resolved(...), $input);
    }

    public function count(string $name): ?int
    {
        $value = $this->at($name);

        return is_int($value) ? $value : null;
    }

    public function filled(string $words): string
    {
        return (string) preg_replace_callback('/\{\d+\/[^{}]*\}/', function (array $named): string {
            $value = $this->at($named[0]);

            return is_string($value) ? $value : ($value === null ? $named[0] : json_encode($value, JSON_THROW_ON_ERROR));
        }, $words);
    }

    private function resolved(mixed $value): mixed
    {
        if (is_string($value) && preg_match('/^\{\d+\/[^{}]*\}$/D', $value) === 1) {
            return $this->at($value) ?? throw new LogicException("The script names {$value}, which no earlier call returned.");
        }
        if (! is_array($value)) {
            return $value;
        }
        if (is_string($value['$words'] ?? null)) {
            return __($value['$words']);
        }
        if (is_string($value['$each'] ?? null)) {
            /** @var array{'$each': string, key: string, value: string} $value */
            return Arr::pluck((array) $this->at($value['$each']), $value['value'], $value['key']);
        }

        return array_map($this->resolved(...), $value);
    }

    private function at(string $name): mixed
    {
        [$call, $pointer] = explode('/', trim($name, '{}'), 2);

        return data_get($this->outputs[(int) $call] ?? null, str_replace('/', '.', $pointer));
    }
}
