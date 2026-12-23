<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

/** @internal */
final readonly class Argument
{
    /** @param array<string, mixed> $bounds What its JSON Schema says beside the type. */
    public function __construct(public ArgumentType $type, public string $description, public bool $isRequired = false, private array $bounds = []) {}

    /** @return array<string, mixed> */
    public function schema(): array
    {
        $schema = [...$this->type->schema(), ...$this->bounds];
        // A client may write an argument that it leaves out as null.
        if (! $this->isRequired) {
            $schema['type'] = [...(array) $schema['type'], 'null'];
        }

        return [...$schema, ...($this->description === '' ? [] : ['description' => $this->description])];
    }

    /** @return list<mixed> */
    public function rules(): array
    {
        $longest = $this->bounds['maxLength'] ?? null;

        return [$this->isRequired ? 'present' : 'nullable', ...$this->type->rules(), ...(is_int($longest) ? ["max:{$longest}"] : [])];
    }
}
