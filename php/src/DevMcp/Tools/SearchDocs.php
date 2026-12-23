<?php

declare(strict_types=1);

namespace Halogen\DevMcp\Tools;

use Halogen\DevMcp\DevTool;
use Halogen\DevMcp\Docs;

/** @internal */
final class SearchDocs extends DevTool
{
    public function __construct(private readonly Docs $docs) {}

    protected function answer(array $arguments): array
    {
        return ['matches' => $this->docs->search($arguments['query'], $arguments['page'] ?? null)];
    }
}
