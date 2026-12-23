<?php

declare(strict_types=1);

namespace Halogen\Authorization;

/** What a check of the panel's protects. */
enum AbilitySubject
{
    /** Its access, its menus, its Activity page and its own actions. */
    case Panel;

    /** Its policy, its record pages, its actions, and what its form, its table, its infolist and its relation managers show. */
    case Resource;

    /** A page or a dashboard, with its form and its actions. */
    case Page;
}
