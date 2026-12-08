<?php

namespace App\Http\Resources\Api\V1;

use App\Vouchers\RuleCheck;
use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

final class RuleCheckResource extends JsonResource
{
    public function __construct(RuleCheck $check)
    {
        parent::__construct($check);
    }

    /**
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        /** @var RuleCheck $check */
        $check = $this->resource;

        return [
            'key' => $check->key,
            'label' => $check->label,
            'passed' => $check->result->passed,
            'message' => $check->result->message,
        ];
    }
}
