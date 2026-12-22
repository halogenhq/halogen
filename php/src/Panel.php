<?php

declare(strict_types=1);

namespace Halogen;

use InvalidArgumentException;
use LogicException;

final class Panel
{
    private string $path;

    private ?string $brandName = null;

    private ?Renderer $renderer = null;

    private function __construct(private readonly string $id)
    {
        $this->path = $id;
    }

    /** @param string $id In kebab case. The panel is served at `/{id}` unless `path()` says otherwise. */
    public static function make(string $id): self
    {
        if (preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $id) !== 1) {
            throw new InvalidArgumentException("The panel's ID [{$id}] isn't in kebab case: use lowercase letters and digits between single dashes, such as `admin`.");
        }

        return new self($id);
    }

    public function path(string $path): self
    {
        $this->path = trim($path, '/');

        return $this;
    }

    /** The application's name, unless set. */
    public function brandName(string $name): self
    {
        $this->brandName = $name;

        return $this;
    }

    /** @param class-string<Renderer> $renderer */
    public function renderer(string $renderer): self
    {
        $this->renderer = new $renderer;

        return $this;
    }

    /** @internal */
    public function definition(): PanelDefinition
    {
        return new PanelDefinition(
            id: $this->id,
            path: $this->path,
            brandName: $this->brandName,
            renderer: $this->renderer?->bundle()
                ?? throw new LogicException("The [{$this->id}] panel has no renderer: choose one with `renderer()`."),
        );
    }
}
