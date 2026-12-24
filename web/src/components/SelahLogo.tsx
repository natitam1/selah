interface SelahLogoProps {
  className?: string;
  /**
   * "brand" = Cobalt book + white cross (for light backgrounds).
   * "inverted" = White book + Cobalt primary cross (for dark/cobalt backgrounds).
   * "stamp" = currentColor book with cutout cross.
   */
  variant?: "brand" | "inverted" | "stamp";
}

export function SelahLogo({ className = "h-5 w-5", variant = "brand" }: SelahLogoProps) {
  const bookFill =
    variant === "stamp"
      ? "currentColor"
      : variant === "inverted"
        ? "#FFFFFF"
        : "#3646FF";
  const crossFill = variant === "inverted" ? "#3646FF" : "#FFFFFF";

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="16 15 96 96"
      fill="none"
      className={className}
      aria-hidden="true"
    >
      <path
        d="M18 30 C18 25.2 21.8 22 26.8 22.8 C40.5 24.8 52.8 29.8 64 36.2 C75.2 29.8 87.5 24.8 101.2 22.8 C106.2 22 110 25.2 110 30 V96.5 C110 101.6 105.6 105.2 100.6 103.5 L69.5 92.6 V64.5 H84.5 V53.5 H69.5 V42.5 H58.5 V53.5 H43.5 V64.5 H58.5 V92.6 L27.4 103.5 C22.4 105.2 18 101.6 18 96.5 Z"
        fill={bookFill}
      />
      {variant !== "stamp" && (
        <path
          d="M58.5 42.5 H69.5 V53.5 H84.5 V64.5 H69.5 V92.6 L64 90.7 L58.5 92.6 V64.5 H43.5 V53.5 H58.5 Z"
          fill={crossFill}
        />
      )}
    </svg>
  );
}
