<?php

declare(strict_types=1);

namespace Halogen\Action;

/** A resource's page. */
enum Page
{
    case Index;
    case Create;
    case View;
    case Edit;
}
