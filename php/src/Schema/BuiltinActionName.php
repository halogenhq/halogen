<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum BuiltinActionName: string
{
    case Edit = 'edit';
    case View = 'view';
    case Delete = 'delete';
    case Create = 'create';
    case Attach = 'attach';
    case Detach = 'detach';
    case Associate = 'associate';
    case Dissociate = 'dissociate';
    case Export = 'export';
    case Import = 'import';
    case Restore = 'restore';
    case ForceDelete = 'force-delete';
}
