<?php

namespace App\Vouchers\Exceptions;

use RuntimeException;

/**
 * A voucher rule is wrongly set up in the database: a data error, not something the customer did.
 * Whatever the cause, the check fails closed on that rule.
 */
abstract class RuleMisconfiguration extends RuntimeException {}
