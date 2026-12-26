<?php

declare(strict_types=1);

namespace Halogen\DevMcp\Tools;

use Halogen\DevMcp\DevelopedPanels;
use Halogen\DevMcp\PanelTool;

/** @internal */
final class PageSchema extends PanelTool
{
    protected function read(DevelopedPanels $panels, array $arguments): array
    {
        return $panels->pageSchema($arguments['panel'], $arguments['resource'], $arguments['page'], $arguments['as']);
    }
}
