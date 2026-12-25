<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AiAccessState extends WireObject
{
    /**
     * @param  list<AiClientItem>  $clients
     * @param  list<AccessTokenItem>  $tokens
     */
    public function __construct(
        public array $clients,
        public bool $isOwn,
        public array $tokens,
        public string|Absent $clientsUrl = Absent::Property,
        public string|Absent $mcpUrl = Absent::Property,
        public NewAccessTokenOptions|Absent $newToken = Absent::Property,
        public string|Absent $tokensUrl = Absent::Property,
    ) {}
}
