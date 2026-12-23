<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Illuminate\Container\Attributes\Singleton;
use LogicException;
use stdClass;

/**
 * What the server says of itself and of its tools, which is the same in every language.
 *
 * @internal
 */
#[Singleton]
final readonly class Definition
{
    public string $instructions;

    public string $closed;

    /** @var array<string, stdClass> */
    private array $tools;

    public function __construct()
    {
        /** @var object{instructions: string, closed: string, tools: list<stdClass&object{name: string}>} $file */
        $file = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/resources/dev-mcp/server.json'), flags: JSON_THROW_ON_ERROR);
        $this->instructions = $file->instructions;
        $this->closed = $file->closed;
        $this->tools = array_column($file->tools, null, 'name');
    }

    public function tool(string $name): stdClass
    {
        return $this->tools[$name] ?? throw new LogicException("The development server defines no tool [{$name}].");
    }
}
