<?php

declare(strict_types=1);

namespace Halogen\Action;

/** @internal */
enum ActionKind
{
    case Record;
    case Bulk;
    case Resource;
    case Url;
    // A link of a page that has no record.
    case PageUrl;
    // On what a form holds as the user fills it in.
    case Form;
}
