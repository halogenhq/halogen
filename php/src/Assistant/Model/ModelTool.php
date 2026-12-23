<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\JsonSchema\JsonSchema as Types;
use Illuminate\JsonSchema\Types\Type;
use Laravel\Ai\Contracts\Tool;
use Laravel\Ai\Tools\Request;
use LogicException;

/**
 * A tool as the model reads it. The run calls it, never the SDK.
 *
 * @internal
 */
final readonly class ModelTool implements Tool
{
    /** @param array<string, mixed> $input The JSON Schema of its arguments. */
    public function __construct(private string $name, private string $description, public array $input) {}

    public function name(): string
    {
        return $this->name;
    }

    public function description(): string
    {
        return $this->description;
    }

    public function handle(Request $request): string
    {
        throw new LogicException('The assistant\'s run calls its tools.');
    }

    /**
     * What a gateway of the host's own reads, in the SDK's types, which can't hold every schema.
     *
     * @return array<string, Type>
     */
    public function schema(JsonSchema $schema): array
    {
        $required = (array) ($this->input['required'] ?? []);
        $types = [];
        foreach ((array) ($this->input['properties'] ?? []) as $name => $property) {
            /** @var array<string, mixed> $property */
            $property = (array) $property;
            $type = rescue(fn (): Type => Types::fromArray($property), report: false);
            if ($type instanceof Type) {
                $types[(string) $name] = in_array($name, $required, true) ? $type->required() : $type;
            }
        }

        return $types;
    }
}
