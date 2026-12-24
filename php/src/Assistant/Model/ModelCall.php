<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

/**
 * A tool call as the model wrote it. Arguments that aren't JSON are their text.
 *
 * @internal
 */
final readonly class ModelCall
{
    public function __construct(
        public string $id,
        public string $name,
        public mixed $arguments,
    ) {}

    public static function written(string $id, string $name, string $arguments): self
    {
        if (trim($arguments) === '') {
            return new self($id, $name, []);
        }

        return new self($id, $name, json_validate($arguments) ? json_decode($arguments, true) : $arguments);
    }
}
