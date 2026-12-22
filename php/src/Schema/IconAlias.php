<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum IconAlias: string
{
    case DashboardNavigationItem = 'dashboardNavigationItem';
    case SidebarGroupCollapseButton = 'sidebarGroupCollapseButton';
    case TopbarOpenDatabaseNotificationsButton = 'topbarOpenDatabaseNotificationsButton';
    case ThemeSwitcherLightButton = 'themeSwitcherLightButton';
    case ThemeSwitcherDarkButton = 'themeSwitcherDarkButton';
    case ThemeSwitcherSystemButton = 'themeSwitcherSystemButton';
    case UserMenuLogoutButton = 'userMenuLogoutButton';
    case TablesSearchField = 'tablesSearchField';
    case TablesFiltersTriggerButton = 'tablesFiltersTriggerButton';
    case CreateAction = 'createAction';
    case ViewAction = 'viewAction';
    case EditAction = 'editAction';
    case DeleteAction = 'deleteAction';
    case AttachAction = 'attachAction';
    case DetachAction = 'detachAction';
    case AssociateAction = 'associateAction';
    case DissociateAction = 'dissociateAction';
    case ExportAction = 'exportAction';
    case ImportAction = 'importAction';
    case RestoreAction = 'restoreAction';
    case ForceDeleteAction = 'forceDeleteAction';
}
