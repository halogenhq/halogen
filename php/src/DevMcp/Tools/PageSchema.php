<?php

declare(strict_types=1);

namespace Halogen\DevMcp\Tools;

use Halogen\DevMcp\DevelopedPanels;
use Halogen\DevMcp\DevTool;

/** @internal */
final class PageSchema extends DevTool
{
    public function __construct(private readonly DevelopedPanels $panels) {}

    protected function answer(array $arguments): array
    {
        return $this->panels->pageSchema($arguments['panel'], $arguments['resource'], $arguments['page'], $arguments['as']);
    }
}
