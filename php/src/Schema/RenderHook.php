<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum RenderHook: string
{
    case HeadEnd = 'headEnd';
    case BodyEnd = 'bodyEnd';
    case LoginFormBefore = 'loginFormBefore';
    case LoginFormAfter = 'loginFormAfter';
    case RequestPasswordResetFormBefore = 'requestPasswordResetFormBefore';
    case RequestPasswordResetFormAfter = 'requestPasswordResetFormAfter';
    case ResetPasswordFormBefore = 'resetPasswordFormBefore';
    case ResetPasswordFormAfter = 'resetPasswordFormAfter';
    case SidebarNavStart = 'sidebarNavStart';
    case SidebarNavEnd = 'sidebarNavEnd';
    case UserMenuBefore = 'userMenuBefore';
    case UserMenuAfter = 'userMenuAfter';
    case TopbarStart = 'topbarStart';
    case TopbarEnd = 'topbarEnd';
    case TenantMenuBefore = 'tenantMenuBefore';
    case TenantMenuAfter = 'tenantMenuAfter';
    case GlobalSearchBefore = 'globalSearchBefore';
    case GlobalSearchAfter = 'globalSearchAfter';
    case ContentBefore = 'contentBefore';
    case ContentAfter = 'contentAfter';
    case PageHeaderHeadingBefore = 'pageHeaderHeadingBefore';
    case PageHeaderHeadingAfter = 'pageHeaderHeadingAfter';
    case PageHeaderActionsBefore = 'pageHeaderActionsBefore';
    case PageHeaderActionsAfter = 'pageHeaderActionsAfter';
    case PageHeaderWidgetsBefore = 'pageHeaderWidgetsBefore';
    case PageHeaderWidgetsAfter = 'pageHeaderWidgetsAfter';
    case PageFooterWidgetsBefore = 'pageFooterWidgetsBefore';
    case PageFooterWidgetsAfter = 'pageFooterWidgetsAfter';
    case SubNavigationBefore = 'subNavigationBefore';
    case SubNavigationAfter = 'subNavigationAfter';
    case ListRecordsTabsStart = 'listRecordsTabsStart';
    case ListRecordsTabsEnd = 'listRecordsTabsEnd';
    case ListRecordsTableBefore = 'listRecordsTableBefore';
    case ListRecordsTableAfter = 'listRecordsTableAfter';
    case RelationManagerBefore = 'relationManagerBefore';
    case RelationManagerAfter = 'relationManagerAfter';
    case TableToolbarStart = 'tableToolbarStart';
    case TableToolbarEnd = 'tableToolbarEnd';
    case TableEmptyStateEnd = 'tableEmptyStateEnd';
    case TableRecordActionsBefore = 'tableRecordActionsBefore';
    case TableRecordActionsAfter = 'tableRecordActionsAfter';
    case FormStart = 'formStart';
    case FormEnd = 'formEnd';
    case ActionModalContentBefore = 'actionModalContentBefore';
    case ActionModalContentAfter = 'actionModalContentAfter';
    case TableWidgetStart = 'tableWidgetStart';
    case TableWidgetEnd = 'tableWidgetEnd';
    case UserMenuItemsBefore = 'userMenuItemsBefore';
    case UserMenuItemsAfter = 'userMenuItemsAfter';
    case TenantMenuItemsBefore = 'tenantMenuItemsBefore';
    case TenantMenuItemsAfter = 'tenantMenuItemsAfter';

    // Every page that has the place shows it, so the props that each visit computes for it come with the page.
    public function isAboveContent(): bool
    {
        return in_array($this, [self::ContentBefore, self::PageHeaderHeadingBefore, self::PageHeaderHeadingAfter, self::FormStart], true);
    }
}
