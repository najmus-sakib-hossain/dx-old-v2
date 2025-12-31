// Test TSX file for dx-check
import React from 'react';

interface Props {
    title: string;
}

console.log("TSX test");

const Component: React.FC<Props> = ({ title }) => {
    debugger;
    var count = 0;
    
    return (
        <div>
            <h1>{title}</h1>
            <p>Count: {count}</p>
        </div>
    );
};

export default Component;
