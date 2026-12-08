<?php

namespace App\Http\Controllers\Api\V1;

use App\Http\Controllers\Controller;
use App\Http\Requests\Api\V1\CheckVoucherRequest;
use App\Http\Resources\Api\V1\VoucherCheckResource;
use App\Vouchers\Exceptions\VoucherNotFound;
use App\Vouchers\VoucherChecker;
use Illuminate\Http\JsonResponse;

/**
 * POST /api/v1/check-voucher {"code": "FÉCHO"}
 *
 * 200 whether the voucher is valid or not (the check itself succeeded), 404 for an unknown code.
 */
final class CheckVoucherController extends Controller
{
    public function __invoke(CheckVoucherRequest $request, VoucherChecker $checker): VoucherCheckResource|JsonResponse
    {
        try {
            return new VoucherCheckResource($checker->check($request->code()));
        } catch (VoucherNotFound) {
            return response()->json(['message' => 'Ce code promo est inconnu.'], 404);
        }
    }
}
