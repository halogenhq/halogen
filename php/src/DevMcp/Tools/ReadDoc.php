<?php

declare(strict_types=1);

namespace Halogen\DevMcp\Tools;

use Halogen\DevMcp\DevTool;
use Halogen\DevMcp\Docs;

/** @internal */
final class ReadDoc extends DevTool
{
    public function __construct(private readonly Docs $docs) {}

    protected function answer(array $arguments): array
    {
        return $this->docs->read($arguments['page'], $arguments['heading'] ?? null);
    }
}
