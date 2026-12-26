<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Halogen\InvalidDeclarations;
use Laravel\Mcp\Request;
use Laravel\Mcp\Response;
use Laravel\Mcp\ResponseFactory;
use Laravel\Mcp\Server\Tool;
use stdClass;
use Throwable;

/**
 * A tool as `server.json` describes it, under the name of its class.
 *
 * @internal
 */
abstract class DevTool extends Tool
{
    /**
     * @param  array<string, string>  $arguments  What the tool's input schema takes.
     * @return array<string, mixed>
     *
     * @throws Refusal
     */
    abstract protected function answer(array $arguments): array;

    /** @return array{name: string, title: string, description: string, inputSchema: array<string, mixed>, outputSchema: array<string, mixed>, annotations: array<string, mixed>} */
    public function toArray(): array
    {
        /** @var array{name: string, title: string, description: string, inputSchema: array<string, mixed>, outputSchema: array<string, mixed>, annotations: array<string, mixed>} */
        return array_map(fn (mixed $part): mixed => $part instanceof stdClass ? (array) $part : $part, (array) $this->definition());
    }

    public function handle(Request $request): Response|ResponseFactory
    {
        $answer = $this->respond($request->all());

        return is_string($answer) ? Response::error($answer) : Response::structured($answer);
    }

    /**
     * @param  array<mixed>  $sent
     * @return array<string, mixed>|string The answer, or what is wrong with the call.
     */
    public function respond(array $sent): array|string
    {
        try {
            return $this->answer($this->arguments($sent));
        } catch (Refusal|InvalidDeclarations $refusal) {
            return $refusal->getMessage();
        } catch (Throwable $error) {
            report($error);

            return "The tool failed. The application's log has the error.";
        }
    }

    /**
     * @param  array<mixed>  $sent
     * @return array<string, string>
     */
    private function arguments(array $sent): array
    {
        /** @var object{properties: object, required: list<string>} $schema */
        $schema = $this->definition()->inputSchema;
        /** @var array<string, object{enum?: list<string>}> $taken */
        $taken = (array) $schema->properties;
        foreach (array_keys($sent) as $name) {
            if (! isset($taken[$name])) {
                throw new Refusal("Unknown argument `{$name}`.");
            }
        }
        foreach ($schema->required as $name) {
            if (! array_key_exists($name, $sent)) {
                throw new Refusal("`{$name}` is required.");
            }
        }
        $arguments = [];
        foreach ($sent as $name => $value) {
            if (! is_string($value)) {
                throw new Refusal("`{$name}` must be a string.");
            }
            $allowed = $taken[$name]->enum ?? [];
            if ($allowed !== [] && ! in_array($value, $allowed, true)) {
                throw new Refusal("`{$name}` must be one of: ".implode(', ', $allowed).'.');
            }
            $arguments[(string) $name] = $value;
        }

        return $arguments;
    }

    private function definition(): stdClass
    {
        return app(Definition::class)->tool($this->name());
    }
}
