<?php

declare(strict_types=1);

namespace Halogen\DevMcp\Tools;

use Halogen\DevMcp\DevelopedPanels;
use Halogen\DevMcp\PanelTool;

/** @internal */
final class DescribeResource extends PanelTool
{
    protected function read(DevelopedPanels $panels, array $arguments): array
    {
        return $panels->describe($arguments['panel'], $arguments['resource']);
    }
}
