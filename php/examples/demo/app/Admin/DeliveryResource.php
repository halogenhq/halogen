<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Api\DeliveryStats;
use App\Admin\Api\ReportedDelivery;
use App\Models\Delivery;
use App\Models\Issue;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\ResourceWithoutPages;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Validation\Rule;

/**
 * The newsletter's deliveries, which its provider's script reports on an editor's token. No desk works on them, so the
 * resource has no pages.
 *
 * @extends ResourceWithoutPages<Delivery>
 */
final class DeliveryResource extends ResourceWithoutPages
{
    protected string $model = Delivery::class;

    protected ?string $input = ReportedDelivery::class;

    public function __construct(private readonly CurrentTenant $publication) {}

    public function tenantOwnershipRelationship(Columns $delivery): Relation
    {
        return $delivery->issue;
    }

    public function represent(Model $delivery): DeliveryStats
    {
        return new DeliveryStats($delivery->issue_id, $delivery->delivered, $delivery->opened, $delivery->bounced);
    }

    /** An issue of the magazine, which has one delivery. */
    public function rules(?Model $delivery): array
    {
        return [
            'issue_id' => [
                Rule::exists(Issue::class, 'id')->where(fn (Builder $issues) => $issues->where('publication_id', $this->publication->get()?->getKey())),
                Rule::unique(Delivery::class)->ignore($delivery),
            ],
            'delivered' => ['min:0'],
            'opened' => ['min:0', 'lte:delivered'],
            'bounced' => ['min:0'],
        ];
    }

    public function api(Columns $delivery): ApiAccess
    {
        return ApiAccess::read()
            ->create()
            ->update()
            ->description('How each issue of the newsletter reached its readers, as its provider reports it.');
    }

    public function ai(Columns $delivery): AiAccess
    {
        return AiAccess::read()->description('How each issue of the newsletter reached its readers, as its provider reports it.');
    }
}
