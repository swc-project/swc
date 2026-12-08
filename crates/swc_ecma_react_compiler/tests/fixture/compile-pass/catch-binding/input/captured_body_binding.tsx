import { useState } from "react";

export function Form({ submit }) {
    const [errors, setErrors] = useState({});
    const onClick = async () => {
        try {
            await submit();
        } catch (e) {
            const fieldErrors = e.fieldErrors;
            setErrors((prev) => ({ ...prev, ...fieldErrors }));
        }
    };
    return <button onClick={onClick}>{Object.keys(errors).length}</button>;
}
