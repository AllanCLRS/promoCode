<?php

namespace App\Http\Resources\Api\V1;

use App\Vouchers\VoucherCheckResult;
use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

final class VoucherCheckResource extends JsonResource
{
    public function __construct(VoucherCheckResult $result)
    {
        parent::__construct($result);
    }

    /**
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        /** @var VoucherCheckResult $result */
        $result = $this->resource;

        return [
            'code' => $result->code,
            'valid' => $result->isValid(),
            'message' => $result->isValid()
                ? 'Ce code promo est valable.'
                : "Ce code promo n'est pas valable pour le moment.",
            'rules' => RuleCheckResource::collection($result->checks),
            'checked_at' => $result->checkedAt->toIso8601String(),
        ];
    }
}
